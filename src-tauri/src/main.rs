// No console window behind the app on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod brain;
mod platform;

use base64::Engine;
use brain::{
    sits_high, window_corner,
    look, nearest, snack, Brain, Rect, Settings, Store, Todo, World, ACTS, DUOS, EVENTS, ITEMS, ROLES, SKINS, TICK_MS,
};
use chrono::{Datelike, Timelike};
use serde_json::{json, Value};
use std::{
    fs,
    path::PathBuf,
    sync::Mutex,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{
    menu::MenuBuilder, tray::TrayIconBuilder, AppHandle, LogicalPosition, LogicalSize, Manager,
    State, WebviewWindow, WindowEvent,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const LABELS: [&str; 2] = ["pet", "pet2"];
const MAX_PICTURE_BYTES: usize = 2 * 1024 * 1024;

/// One monitor, in the points that window positions use.
#[derive(Clone, Copy)]
struct Screen {
    /// Without the menu bar, dock or taskbar.
    usable: Rect,
    full: Rect,
}

struct Shared {
    brain: Brain,
    hidden: bool,
    /// The main monitor first.
    screens: Vec<Screen>,
    /// The main monitor's scale, which is what cursor positions are multiplied by.
    scale: f64,
    /// Last state sent to each pet page, so it is only sent on change.
    sent: [String; 2],
}

/// The main monitor's scale and every monitor, the main one first.
fn read_screens(app: &AppHandle) -> Option<(f64, Vec<Screen>)> {
    let primary = app.primary_monitor().ok()??;
    let scale = primary.scale_factor();
    let mut monitors = vec![primary];
    // Windows stays on the main monitor: monitors with different scaling do not share one space there.
    if cfg!(not(windows)) {
        let first = *monitors[0].position();
        let others = app.available_monitors().unwrap_or_default();
        monitors.extend(others.into_iter().filter(|monitor| *monitor.position() != first));
    }
    let screens = monitors
        .iter()
        .map(|monitor| {
            let scale = monitor.scale_factor();
            let rect = |position: tauri::PhysicalPosition<i32>, size: tauri::PhysicalSize<u32>| {
                let corner = position.to_logical::<f64>(scale);
                let room = size.to_logical::<f64>(scale);
                Rect { left: corner.x, top: corner.y, width: room.width, height: room.height }
            };
            let area = monitor.work_area();
            Screen {
                usable: rect(area.position, area.size),
                full: rect(*monitor.position(), *monitor.size()),
            }
        })
        .collect();
    Some((scale, screens))
}

fn usable(screens: &[Screen]) -> Vec<Rect> {
    screens.iter().map(|screen| screen.usable).collect()
}

fn data_dir() -> PathBuf {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    PathBuf::from(home.unwrap_or_default()).join(".desktop-pet")
}

fn load_store() -> Store {
    let path = data_dir().join("store.json");
    let mut store = match fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|error| {
            // Keep the unreadable file so notes are not lost to the next save.
            eprintln!("store unreadable, starting fresh: {error}");
            let _ = fs::rename(&path, path.with_extension("broken"));
            Store::default()
        }),
        Err(_) => Store::default(),
    };
    store.upgrade();
    store
}

fn save_store(store: &Store) {
    let path = data_dir().join("store.json");
    let draft = path.with_extension("tmp");
    let saved = serde_json::to_string_pretty(store)
        .map_err(std::io::Error::from)
        .and_then(|text| fs::write(&draft, text))
        .and_then(|_| fs::rename(&draft, &path));
    if let Err(error) = saved {
        eprintln!("could not save store: {error}");
    }
}

/// Events that hooks and scripts appended since the last look.
fn take_events() -> Vec<String> {
    let inbox = data_dir().join("events");
    let taken = data_dir().join("events.taken");
    if fs::rename(&inbox, &taken).is_err() {
        return Vec::new();
    }
    let text = fs::read_to_string(&taken).unwrap_or_default();
    let _ = fs::remove_file(&taken);
    text.lines().map(str::to_string).collect()
}

/// Names of the user's own characters.
fn custom_characters() -> Vec<String> {
    let Ok(entries) = fs::read_dir(data_dir().join("characters")) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect()
}

/// The user's picture for this act, falling back to their walking picture.
fn character_art(skin: &str, act: &str) -> Option<String> {
    let name = skin.strip_prefix("custom:")?;
    if !custom_characters().iter().any(|known| known == name) {
        return None;
    }
    let folder = data_dir().join("characters").join(name);
    let types = [
        ("gif", "image/gif"),
        ("png", "image/png"),
        ("webp", "image/webp"),
        ("jpg", "image/jpeg"),
        ("svg", "image/svg+xml"),
    ];
    [act, "walk"].iter().find_map(|file| {
        types.iter().find_map(|(extension, mime)| {
            let bytes = fs::read(folder.join(format!("{file}.{extension}"))).ok()?;
            let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
            Some(format!("data:{mime};base64,{encoded}"))
        })
    })
}

/// Stores an uploaded picture as a new character.
fn write_character(name: &str, data_url: &str) -> Result<(), String> {
    let clean = !name.is_empty()
        && name.len() <= 24
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !clean {
        return Err("Use letters, numbers, - or _ (up to 24).".into());
    }
    let (header, encoded) = data_url.split_once(";base64,").ok_or("That is not a picture.")?;
    let extension = match header {
        "data:image/png" => "png",
        "data:image/gif" => "gif",
        "data:image/webp" => "webp",
        "data:image/jpeg" => "jpg",
        _ => return Err("Use a PNG, GIF, WebP or JPEG.".into()),
    };
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| "The picture could not be read.")?;
    if bytes.len() > MAX_PICTURE_BYTES {
        return Err("The picture is bigger than 2 MB.".into());
    }
    let folder = data_dir().join("characters").join(name);
    fs::create_dir_all(&folder)
        .and_then(|_| fs::write(folder.join(format!("walk.{extension}")), bytes))
        .map_err(|error| format!("Could not save: {error}"))
}

fn pet_index(window: &WebviewWindow) -> usize {
    usize::from(window.label() == LABELS[1])
}

fn cursor_position(app: &AppHandle, scale: f64) -> (f64, f64) {
    app.cursor_position()
        .map(|point| (point.x / scale, point.y / scale))
        .unwrap_or((-1.0, -1.0))
}

fn world(screens: &[Screen], windows: Vec<Rect>, cursor_x: f64) -> World {
    let main = screens[0].usable;
    World {
        left: main.left,
        right: main.left + main.width,
        top: main.top,
        floor: main.top + main.height,
        windows,
        cursor_x,
        screens: usable(screens),
    }
}

fn world_now(app: &AppHandle, shared: &Shared) -> World {
    let windows = platform::windows(shared.scale).into_iter().map(|(_, rect)| rect).collect();
    world(&shared.screens, windows, cursor_position(app, shared.scale).0)
}

fn open_dashboard(app: &AppHandle) {
    let Some(panel) = app.get_webview_window("panel") else {
        return;
    };
    eprintln!("opening the dashboard");
    if let Err(error) = panel.show().and_then(|_| panel.set_focus()) {
        eprintln!("could not open the dashboard: {error}");
    }
}

#[tauri::command]
fn ready(window: WebviewWindow, shared: State<Mutex<Shared>>) {
    shared.lock().unwrap().sent[pet_index(&window)].clear();
}

#[tauri::command]
fn hold(
    held: bool,
    throw: Option<(f64, f64)>,
    window: WebviewWindow,
    shared: State<Mutex<Shared>>,
) {
    let index = pet_index(&window);
    let mut shared = shared.lock().unwrap();
    shared.brain.grab(index, held);
    if let Some((speed_x, speed_y)) = throw.filter(|_| !held) {
        shared.brain.fling(index, speed_x, speed_y);
    }
    let pet = &shared.brain.pets[index];
    eprintln!("pet{index} held={held} at x={:.0} y={:.0}", pet.x, pet.y);
}

#[tauri::command]
fn drag(x: f64, y: f64, window: WebviewWindow, shared: State<Mutex<Shared>>) {
    let position = {
        let mut shared = shared.lock().unwrap();
        let areas = usable(&shared.screens);
        let size = shared.brain.store.settings.size;
        // The OS keeps windows below the menu bar, so the sums must use the same limit.
        let top = nearest(&areas, x + size * 0.75, y + size).map_or(0.0, |index| areas[index].top);
        let pet = &mut shared.brain.pets[pet_index(&window)];
        let y = y.max(top);
        // The window is 1.5 pets wide and tall, with the pet at the bottom middle.
        pet.x = x + size * 0.25;
        pet.y = y + size * 0.5;
        LogicalPosition::new(x, y)
    };
    if let Err(error) = window.set_position(position) {
        eprintln!("drag move failed: {error}");
    }
}

#[tauri::command]
fn poke(window: WebviewWindow, shared: State<Mutex<Shared>>) {
    shared.lock().unwrap().brain.poke(pet_index(&window));
}

#[tauri::command]
fn dashboard(app: AppHandle) {
    open_dashboard(&app);
}

#[tauri::command]
fn get_state(shared: State<Mutex<Shared>>) -> Value {
    let shared = shared.lock().unwrap();
    let brain = &shared.brain;
    let custom: Vec<String> =
        custom_characters().into_iter().map(|name| format!("custom:{name}")).collect();
    json!({
        "store": brain.store,
        "level": brain.level(),
        "quiet": brain.quiet(),
        "calm": brain.calm,
        "items": ITEMS,
        "stage": brain.stage(),
        "unlocked": brain.unlocked(),
        "missions": brain.missions(),
        "skins": SKINS.iter().map(|skin| skin.to_string()).chain(custom).collect::<Vec<_>>(),
        "roles": ROLES,
        "acts": ACTS,
        "duos": DUOS,
        "events": EVENTS,
        "pomodoro": brain.pomodoro.map(|(focusing, ticks)| json!({
            "focusing": focusing,
            "minutes": ticks / brain::secs(60) + 1,
        })),
    })
}

#[tauri::command]
fn save_settings(mut settings: Settings, shared: State<Mutex<Shared>>) {
    settings.size = settings.size.clamp(96.0, 256.0);
    settings.speed = settings.speed.clamp(0.25, 3.0);
    settings.flight_height = settings.flight_height.clamp(0.3, 6.0);
    let mut shared = shared.lock().unwrap();
    shared.brain.apply_settings(settings);
    shared.sent = Default::default();
    save_store(&shared.brain.store);
}

#[tauri::command]
fn save_todos(todos: Vec<Todo>, shared: State<Mutex<Shared>>) {
    let done = |list: &[Todo]| list.iter().filter(|todo| todo.done).count() as u32;
    let mut shared = shared.lock().unwrap();
    let newly_done = done(&todos).saturating_sub(done(&shared.brain.store.todos));
    shared.brain.store.todos = todos;
    shared.brain.finish_todos(newly_done);
    save_store(&shared.brain.store);
}

#[tauri::command]
fn wear_item(picture: String, shared: State<Mutex<Shared>>) {
    let mut shared = shared.lock().unwrap();
    shared.brain.wear_item(&picture);
    shared.sent = Default::default();
    save_store(&shared.brain.store);
}

#[tauri::command]
fn tic_tac_toe(board: Vec<u8>, shared: State<Mutex<Shared>>) -> Result<Value, String> {
    let mut board: [u8; 9] = board.try_into().map_err(|_| "The board needs 9 cells.")?;
    let result = shared.lock().unwrap().brain.tic_tac_toe(&mut board);
    Ok(json!({ "board": board, "result": result }))
}

#[tauri::command]
fn save_character(name: String, data_url: String) -> Result<(), String> {
    write_character(&name, &data_url)
}

fn do_action(app: &AppHandle, name: &str) {
    if name == "dashboard" {
        return open_dashboard(app);
    }
    let shared = app.state::<Mutex<Shared>>();
    let mut shared = shared.lock().unwrap();
    eprintln!("action: {name}");
    match name {
        "quit" => {
            save_store(&shared.brain.store);
            app.exit(0);
        }
        "toggle" => {
            shared.hidden = !shared.hidden;
            if shared.hidden {
                shared.brain.hidden_by_user();
            }
        }
        "wake" => shared.brain.wake(),
        "calm" => shared.brain.toggle_calm(),
        "feed" => shared.brain.feed(),
        "water" => shared.brain.drank_water(),
        "pomodoro" => shared.brain.toggle_pomodoro(),
        "play_all" => shared.brain.play_all(),
        "surprise" => {
            let world = world_now(app, &shared);
            let shows = ["dance", "sing", "stunt", "bike", "car", "swing", "fight", "hug"];
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
            shared.brain.trick(shows[now.subsec_micros() as usize % shows.len()], &world);
        }
        trick => {
            let world = world_now(app, &shared);
            shared.brain.trick(trick, &world);
        }
    }
}

#[tauri::command]
fn action(name: String, app: AppHandle) {
    do_action(&app, &name);
}

/// Draws a screen-wide effect. The window ignores the mouse, and `animate` hides it once
/// `until` passes.
fn screen_effect(
    app: &AppHandle,
    area: Rect,
    script: String,
    lasts: Duration,
    until: &mut Option<Instant>,
) {
    let Some(overlay) = app.get_webview_window("fx") else {
        return;
    };
    // Never cover the screen unless clicks are sure to pass through.
    if let Err(error) = overlay.set_ignore_cursor_events(true) {
        eprintln!("screen effect skipped, click-through failed: {error}");
        return;
    }
    // Size before position: resizing moves the top edge on macOS.
    let moved = overlay
        .set_size(LogicalSize::new(area.width, area.height))
        .and_then(|_| overlay.set_position(LogicalPosition::new(area.left, area.top)));
    if let Err(error) = moved {
        eprintln!("could not move the effect window: {error}");
    }
    let _ = overlay.eval(script);
    let _ = overlay.show();
    let end = Instant::now() + lasts;
    *until = Some(until.map_or(end, |current| current.max(end)));
    eprintln!(
        "effect window visible={:?} at={:?} size={:?}",
        overlay.is_visible().ok(),
        overlay.outer_position().ok(),
        overlay.outer_size().ok()
    );
}

fn hide_effects(app: &AppHandle) {
    let Some(overlay) = app.get_webview_window("fx") else {
        return;
    };
    let _ = overlay.eval("clear()");
    if let Err(error) = overlay.hide() {
        eprintln!("could not hide the effect window: {error}");
    }
}

/// Which event an app coming to the front should raise for this kind of user.
fn app_event(role: &str, app: &str) -> Option<&'static str> {
    Some(match app {
        "Spotify" | "Music" => "music_app",
        "Code" | "Cursor" | "Xcode" | "idea64" | "IntelliJ IDEA" if role == "developer" => "code_app",
        "Figma" if role == "designer" => "design_app",
        "zoom.us" | "Zoom" | "Slack" | "Microsoft Teams" | "ms-teams" if role == "manager" => {
            "chat_app"
        }
        "Preview" | "Notion" | "Microsoft Word" | "WINWORD"
            if matches!(role, "student" | "writer") =>
        {
            "study_app"
        }
        "Steam" | "steam" if role == "gamer" => "game_app",
        _ => return None,
    })
}

fn animate(app: AppHandle) {
    let windows: Vec<WebviewWindow> =
        LABELS.iter().filter_map(|label| app.get_webview_window(label)).collect();
    let mut seen = Vec::new();
    let mut front_app = String::new();
    let mut shown = [false; 2];
    let mut ignoring = [false; 2];
    let mut placed = [(f64::NAN, f64::NAN, f64::NAN); 2];
    let mut mouse = (-1.0, -1.0);
    let (mut busy, mut low) = (false, false);
    let mut powered = platform::plugged_in();
    let mut effects_until: Option<Instant> = None;
    // How long a tick really takes against how long it should, so that a web drawn by the
    // effect page keeps time with the buddy hanging from it.
    let mut pace = 1.0;
    let mut ticked = Instant::now();
    let mut scale = app.state::<Mutex<Shared>>().lock().unwrap().scale;

    for tick in 0u64.. {
        // Listing windows is far costlier than a tick, so about 3 times a second is enough.
        if tick % 10 == 0 {
            seen = platform::windows(scale);
        }
        // The mouse is only needed for clicks and eye direction, so 10 times a second is plenty.
        if tick % 3 == 0 {
            mouse = cursor_position(&app, scale);
        }
        let cursor = mouse;
        // Asked outside the lock below, because it starts a process and a drag must not wait for it.
        let battery = (tick % 4000 == 100).then(platform::battery_low);
        // Monitors get plugged in and pulled out. Asked outside the lock, like the battery.
        let screens = (tick % 66 == 33).then(|| read_screens(&app)).flatten();
        let mut moves = Vec::new();
        let mut crashes = Vec::new();
        let mut lightning = None;
        let mut marks = Vec::new();
        let hide_now;
        let mut lights_off = false;
        {
            let shared = app.state::<Mutex<Shared>>();
            let mut shared = shared.lock().unwrap();
            if let Some((main_scale, screens)) = screens {
                scale = main_scale;
                (shared.scale, shared.screens) = (main_scale, screens);
            }

            if tick % 10 == 0 {
                for event in take_events() {
                    eprintln!("event: {event}");
                    // "trick:fight" and friends let a script ask for a show.
                    match event.strip_prefix("trick:") {
                        Some(name) => {
                            let windows = seen.iter().map(|(_, rect)| *rect).collect();
                            let world = world(&shared.screens, windows, cursor.0);
                            shared.brain.trick(name, &world);
                        }
                        None => shared.brain.react(&event),
                    }
                }
                let front = seen.first().map(|(owner, _)| owner.clone()).unwrap_or_default();
                if front != front_app {
                    if let Some(event) = app_event(&shared.brain.store.settings.role, &front) {
                        shared.brain.react(event);
                    } else {
                        let windows = seen.iter().map(|(_, rect)| *rect).collect();
                        let world = world(&shared.screens, windows, cursor.0);
                        shared.brain.hop_to_front(&world);
                    }
                    front_app = front;
                }
                shared.brain.set_idle(platform::idle_seconds());
            }
            if tick % 60 == 0 {
                let now = chrono::Local::now();
                let minute = (now.hour() * 60 + now.minute()) as i32;
                shared.brain.set_date(now.year(), now.month(), now.day());
                shared.brain.set_clock(i64::from(now.num_days_from_ce()), minute);
            }
            // React when a problem starts, not for as long as it lasts.
            if tick % 1000 == 500 {
                let now_busy = platform::cpu_busy();
                if now_busy && !busy {
                    shared.brain.react("cpu_high");
                }
                busy = now_busy;
            }
            if let Some(now_low) = battery {
                if now_low && !low {
                    shared.brain.react("battery_low");
                }
                low = now_low;
            }
            if tick % 2000 == 1999 {
                save_store(&shared.brain.store);
            }

            if tick % 33 == 0 {
                let now_powered = platform::plugged_in();
                if now_powered != powered {
                    eprintln!("charger {}", if now_powered { "plugged in" } else { "pulled out" });
                    shared.brain.react(if now_powered { "plugged" } else { "unplugged" });
                    powered = now_powered;
                }
            }

            let rects = seen.iter().map(|(_, rect)| *rect).collect();
            let hidden = shared.hidden;
            let now = world(&shared.screens, rects, cursor.0);
            let full: Vec<Rect> = shared.screens.iter().map(|screen| screen.full).collect();
            // The monitor to draw an effect on, and the point as seen from its corner.
            let on_screen = |x: f64, y: f64| {
                let area = full[nearest(&full, x, y).unwrap_or(0)];
                (area, x - area.left, y - area.top)
            };
            for index in shared.brain.tick(&now) {
                let pet = &shared.brain.pets[index];
                eprintln!("pet{index} big landing");
                if shared.brain.store.settings.refresh_effect {
                    crashes.push(on_screen(pet.x, pet.y + shared.brain.store.settings.size));
                }
            }

            let size = shared.brain.store.settings.size;
            let count = shared.brain.pet_count();
            if let Some(plugged) = shared.brain.strike.take() {
                if !hidden && shared.brain.store.settings.refresh_effect {
                    // The bolts aim at the middle of each buddy.
                    let centre = |index: usize| {
                        let pet = &shared.brain.pets[index];
                        (pet.x + size / 2.0, pet.y + size / 2.0)
                    };
                    let (area, ..) = on_screen(centre(0).0, centre(0).1);
                    let points: Vec<[f64; 2]> = (0..count)
                        .map(|index| [centre(index).0 - area.left, centre(index).1 - area.top])
                        .collect();
                    lightning = Some((area, format!("charger({plugged},{})", json!(points))));
                }
            }
            hide_now = hidden;
            // Drained even when not shown, so marks never pile up for later.
            for (kind, x, y) in std::mem::take(&mut shared.brain.marks) {
                if kind == "party_off" || kind == "sea_off" {
                    lights_off = true;
                } else if !hidden && shared.brain.store.settings.refresh_effect {
                    let (area, x, y) = on_screen(x, y);
                    let (w, h) = (area.width, area.height);
                    let (script, lasts) = if kind.starts_with("sea_") {
                        (format!("sea(\"{kind}\",{y:.0})"), Duration::from_secs(30))
                    } else if kind == "party" {
                        (format!("party({x:.0},{y:.0})"), Duration::from_secs(40))
                    } else {
                        (format!("mark(\"{kind}\",{x:.0},{y:.0},{w:.0},{h:.0})"), Duration::from_secs(4))
                    };
                    marks.push((area, script, lasts));
                }
            }
            for rope in std::mem::take(&mut shared.brain.ropes) {
                if !hidden && shared.brain.store.settings.refresh_effect {
                    let (area, x1, y1) = on_screen(rope.from.0, rope.from.1);
                    let (x2, y2) = (rope.to.0 - area.left, rope.to.1 - area.top);
                    let ms = (rope.ms as f64 * pace) as u64;
                    let script = if rope.swing.is_empty() {
                        format!(
                            "rope(\"{}\",{x1:.0},{y1:.0},{x2:.0},{y2:.0},{ms},{})",
                            rope.kind, rope.reel
                        )
                    } else {
                        let points: Vec<[f64; 2]> =
                            rope.swing.iter().map(|point| [point.0 - area.left, point.1 - area.top]).collect();
                        format!("swing(\"{}\",{x1:.0},{y1:.0},{},{ms})", rope.kind, json!(points))
                    };
                    marks.push((area, script, Duration::from_millis(ms + 400)));
                }
            }
            let riding = shared.brain.riding;
            let unlocked = shared.brain.unlocked();
            for index in 0..LABELS.len() {
                // A passenger is drawn inside the driver's window.
                let visible = !hidden && index < count && !(riding && index == 1);
                let pet = &shared.brain.pets[index];
                let screen = nearest(&now.screens, pet.x + size / 2.0, pet.y + size / 2.0)
                    .map(|index| now.screens[index]);
                let floor = screen.map_or(now.floor, |screen| screen.top + screen.height);
                let top = screen.map_or(now.top, |screen| screen.top);
                let act = look(pet, size, floor);
                let face = if pet.direction < 0.0 { "left" } else { "right" };
                let settings = &shared.brain.store.settings;
                let wear: Vec<&String> = settings
                    .wear
                    .iter()
                    .filter(|item| unlocked.contains(&item.as_str()))
                    .collect();
                let rider = (riding && index == 0).then(|| settings.skins[1].clone());
                // Which way the eyes look, seen from the buddy: 1 ahead, -1 behind, 0 straight.
                let side = cursor.0 - (pet.x + size / 2.0);
                let gaze = if side.abs() < size * 0.6 {
                    0
                } else {
                    (side.signum() * pet.direction) as i8
                };
                let state = json!({
                    "act": act, "dir": face, "say": pet.say, "wear": wear,
                    "side": pet.side, "high": sits_high(pet, size, top), "leap": pet.leaping,
                    "skin": settings.skins[index], "rider": rider,
                    "sound": settings.sound && index == 0 && !shared.brain.focusing(), "gaze": gaze,
                    "gift": index == 0 && shared.brain.store.gift_waiting,
                    "topper": shared.brain.topper(),
                    "stage": shared.brain.stage(),
                    "food": snack(&settings.skins[index]),
                })
                .to_string();
                // Only the pet itself catches the mouse; the space around it lets clicks through.
                let over_pet = cursor.0 >= pet.x + size * 0.15
                    && cursor.0 <= pet.x + size * 0.85
                    && cursor.1 >= pet.y
                    && cursor.1 <= pet.y + size;
                let catch_mouse = pet.held || over_pet;
                let position = (!pet.held).then(|| {
                    let (x, y) = window_corner(pet, size, top);
                    (x, y, size)
                });
                let art = (state != shared.sent[index])
                    .then(|| character_art(&settings.skins[index], act));
                if art.is_some() {
                    shared.sent[index] = state.clone();
                }
                moves.push((index, visible, state, art, position, catch_mouse));
            }
        }
        // Window calls hop to the main thread, so they run after the lock is released.
        for (index, visible, state, art, position, catch_mouse) in moves {
            let Some(window) = windows.get(index) else {
                continue;
            };
            // A new pose may sit on another side of the window, so the window moves with it.
            let posed = art.is_some();
            if let Some(art) = art {
                let art = serde_json::to_string(&art).unwrap_or_else(|_| "null".into());
                if let Err(error) = window.eval(format!("render({state},{art})")) {
                    eprintln!("render failed: {error}");
                }
                eprintln!("pet{index} {state}");
            }
            // Moving a window is costly; every other tick still looks like walking.
            if let Some((x, y, size)) = position.filter(|_| posed || tick % 2 == 0) {
                // Size before position: resizing moves the top edge on macOS.
                if placed[index].2 != size {
                    let _ = window.set_size(LogicalSize::new(size * 1.5, size * 1.5));
                }
                if placed[index] != (x, y, size) {
                    if let Err(error) = window.set_position(LogicalPosition::new(x, y)) {
                        eprintln!("move failed: {error}");
                    }
                    placed[index] = (x, y, size);
                }
            }
            if visible != shown[index] {
                let result = if visible { window.show() } else { window.hide() };
                match result {
                    Ok(()) => shown[index] = visible,
                    Err(error) => eprintln!("show/hide failed: {error}"),
                }
            }
            if catch_mouse == ignoring[index]
                && window.set_ignore_cursor_events(!catch_mouse).is_ok()
            {
                ignoring[index] = !catch_mouse;
            }
        }
        let short = Duration::from_millis(800);
        if lights_off {
            if let Some(overlay) = app.get_webview_window("fx") {
                let _ = overlay.eval("lightsOff()");
            }
            // Whatever else is drawn gets its few seconds, then the window goes.
            effects_until = effects_until.map(|end| end.min(Instant::now() + Duration::from_secs(4)));
        }
        for (area, x, y) in crashes {
            screen_effect(&app, area, format!("pulse({x:.0},{y:.0})"), short, &mut effects_until);
        }
        if let Some((area, script)) = lightning {
            screen_effect(&app, area, script, short, &mut effects_until);
        }
        for (area, script, lasts) in marks {
            screen_effect(&app, area, script, lasts, &mut effects_until);
        }
        // Ctrl+Alt+P clears the screen at once, for screen sharing.
        if effects_until.is_some_and(|end| hide_now || Instant::now() >= end) {
            hide_effects(&app);
            effects_until = None;
        }
        thread::sleep(Duration::from_millis(TICK_MS));
        pace = 0.95 * pace + 0.05 * (ticked.elapsed().as_secs_f64() * 1000.0 / TICK_MS as f64).clamp(1.0, 2.0);
        ticked = Instant::now();
    }
}

fn main() {
    let hide_shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyP);
    #[allow(unused_mut)]
    let mut app = tauri::Builder::default()
        // Must be first: opening the app again shows the dashboard instead of adding more buddies.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| open_dashboard(app)))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        do_action(app, "toggle");
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            ready, hold, drag, poke, dashboard, get_state, save_settings, save_todos,
            save_character, action, wear_item, tic_tac_toe
        ])
        .on_window_event(|window, event| {
            // Closing the dashboard only hides it, so it can be opened again.
            if let (WindowEvent::CloseRequested { api, .. }, "panel") = (event, window.label()) {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .setup(move |app| {
            fs::create_dir_all(data_dir().join("characters"))?;
            // Events from while the app was closed are stale.
            take_events();
            let (scale, screens) = read_screens(app.handle()).ok_or("no primary monitor")?;
            for screen in &screens {
                eprintln!("screen full={:?} usable={:?}", screen.full, screen.usable);
            }
            #[cfg(target_os = "macos")]
            platform::below_buddies(app.get_webview_window("fx").ok_or("fx window missing")?.ns_window()?);
            let seed = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos() as u64;
            let store = load_store();
            let first_run = !store.settings.onboarded;
            let brain = Brain::new(store, &world(&screens, Vec::new(), 0.0), seed);
            app.manage(Mutex::new(Shared {
                brain,
                hidden: false,
                screens,
                scale,
                sent: Default::default(),
            }));

            let menu = MenuBuilder::new(app)
                .text("dashboard", "Open dashboard")
                .separator()
                .text("surprise", "Surprise me")
                .text("feed", "Feed")
                .text("water", "I drank water")
                .text("party", "DJ party")
                .text("calm", "Focus mode on / off")
                .text("pomodoro", "Start / stop focus timer")
                .text("toggle", "Hide / show  (Ctrl+Alt+P)")
                .separator()
                .text("quit", "Quit")
                .build()?;
            let tray = TrayIconBuilder::new()
                .menu(&menu)
                .on_menu_event(|app, event| do_action(app, event.id.as_ref()));
            #[cfg(target_os = "macos")]
            let tray = tray.title("🐾");
            #[cfg(not(target_os = "macos"))]
            let tray = tray.icon(app.default_window_icon().ok_or("app icon missing")?.clone());
            tray.build(app)?;

            if let Err(error) = app.global_shortcut().register(hide_shortcut) {
                eprintln!("shortcut Ctrl+Alt+P is taken: {error}");
            }
            if first_run {
                open_dashboard(app.handle());
            }
            let handle = app.handle().clone();
            thread::spawn(move || animate(handle));
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("desktop pet failed to start");
    // Has to happen before run(): switching to Accessory from setup() leaves windows off screen.
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    app.run(|_app, _event| {
        // Opening the app again on macOS sends "reopen" instead of starting a second copy.
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = _event {
            open_dashboard(_app);
        }
    });
}
