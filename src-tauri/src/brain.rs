//! What the buddies do. No windows or OS calls here, so all of it can be unit tested.
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub const TICK_MS: u64 = 30;
const GRAVITY: f64 = 2.0;
// Held higher than this above the floor, a buddy gets scared.
const HIGH_HOLD: f64 = 300.0;
const SETTINGS_VERSION: u32 = 2;

/// Ticks in the given number of seconds.
pub const fn secs(seconds: u32) -> u32 {
    seconds * 33
}

/// Acts one buddy can do alone.
pub const ACTS: &[&str] = &[
    "walk", "run", "sit", "sleep", "dance", "sing", "stunt", "bike", "car", "swing", "skate",
    "balloon", "read", "wave", "love", "eat", "cheer", "sad", "work", "alert", "chase", "scared",
    "roll", "bamboo", "nap", "guitar", "kite", "umbrella", "fish", "football", "yoga", "coffee",
    "bubbles", "cake", "special", "zap", "drained",
];
/// Acts that need both buddies.
pub const DUOS: &[&str] = &["fight", "hug", "highfive"];
/// Acts where the second buddy climbs on and rides along.
const RIDES: &[&str] = &["bike", "car", "swing"];
pub const EVENTS: &[&str] = &[
    "working", "permission", "done", "commit", "pass", "fail", "battery_low", "cpu_high", "idle",
    "back", "code_app", "design_app", "chat_app", "study_app", "game_app", "music_app", "water",
    "break", "focus", "rest", "hungry", "morning", "night", "plugged", "unplugged",
];
pub const ROLES: &[&str] =
    &["developer", "designer", "manager", "student", "writer", "gamer", "other"];
pub const SKINS: &[&str] = &[
    "panda", "calico", "bunny", "shiba", "redpanda", "fox", "bear", "koala", "dragon", "pandakid",
    "bunnykid", "cat", "boy", "girl", "neutral",
];

const SONGS: &[&str] = &[
    "La la la, sunny day ♪",
    "Tum ta ta, we ship today ♪",
    "Hum hum, snack time soon ♪",
    "Do re mi, you and me ♪",
    "Boop boop, happy loop ♪",
];

#[derive(Clone, Copy, PartialEq)]
enum Chase {
    No,
    /// The one doing the move runs after its friend.
    Actor,
    /// The friend runs after the one doing the move.
    Friend,
}

/// A character's signature story: the move, how the friend takes it, maybe a chase, and an ending.
/// Each pair is (act, what is said).
#[derive(Clone, Copy)]
struct Script {
    opening: &'static str,
    reaction: (&'static str, &'static str),
    chase: Chase,
    ending: (&'static str, &'static str),
    reply: (&'static str, &'static str),
}

fn script(skin: &str) -> Script {
    let story = |opening, reaction, chase, ending, reply| Script { opening, reaction, chase, ending, reply };
    use Chase::{Actor, Friend, No};
    match skin {
        "dragon" => story("Rawr! Fire!", ("singed", "Hot hot hot!"), Actor, ("love", "Oops, sorry!"), ("sad", "My poor hair!")),
        "boy" => story("Come here, you!", ("scared", "Uh oh, a spear!"), Actor, ("cheer", "Got you!"), ("love", "Just playing!")),
        "girl" => story("Ta-da! Up you go!", ("fly", "I'm floating!"), No, ("cheer", "Magic!"), ("dizzy", "Whoa...")),
        "neutral" => story("Say cheese!", ("dizzy", "My eyes!"), Friend, ("love", "Cute photo!"), ("sad", "Delete it!")),
        "panda" => story("Hi-yah! Kung fu!", ("roll", "Wheee!"), Actor, ("cheer", "Strike!"), ("dizzy", "Everything spins")),
        "cat" => story("Catch the yarn!", ("tangled", "I'm stuck!"), No, ("dance", "Meow meow!"), ("sad", "Untie me!")),
        "calico" => story("Lucky coins!", ("cheer", "We're rich!"), No, ("dance", "Lucky day!"), ("dance", "")),
        "bunny" => story("My carrot!", ("eat", "One bite?"), Friend, ("eat", "Too slow!"), ("sad", "No fair!")),
        "shiba" => story("Woof woof!", ("scared", "Aaah, a dog!"), Actor, ("love", "Just saying hi!"), ("love", "Good dog!")),
        "redpanda" => story("Raaa! Fear me!", ("love", "Aww, so cute!"), No, ("sad", "I was scary..."), ("hug", "There, there")),
        "fox" => story("Fox magic!", ("fly", "Put me down!"), No, ("dance", "Abracadabra!"), ("dizzy", "Never again")),
        "bear" => story("My honey!", ("eat", "Just a taste"), Actor, ("eat", "All mine!"), ("sad", "So sticky...")),
        "koala" => story("My tree.", ("sit", "Can I join?"), No, ("nap", "Zzz"), ("nap", "")),
        "pandakid" => story("Lollipop!", ("cheer", "Share it!"), Friend, ("hug", "Okay, we share"), ("hug", "")),
        "bunnykid" => story("Big bubble!", ("splat", "Ewww!"), Friend, ("love", "Sorry!"), ("cheer", "Got you back!")),
        _ => story("Watch this!", ("cheer", "Wow!"), No, ("love", ""), ("love", "")),
    }
}

/// The longest a chase lasts.
const CHASE_TICKS: u32 = secs(8);

struct Scene {
    actor: usize,
    /// 0 walking into place, 1 the move, 2 the chase, 3 the ending.
    stage: u8,
    ticks_left: u32,
    script: Script,
}

fn default_reaction(event: &str) -> Option<(&'static str, u32, &'static str)> {
    Some(match event {
        "working" => ("work", secs(90), "Working on it..."),
        "permission" => ("alert", secs(30), "I need your permission!"),
        "done" => ("cheer", secs(5), "All done!"),
        "commit" => ("cheer", secs(4), "Committed!"),
        "pass" => ("dance", secs(6), "Tests passed!"),
        "fail" => ("sad", secs(6), "A test failed..."),
        "battery_low" => ("sad", secs(8), "Plug me in!"),
        "cpu_high" => ("scared", secs(5), "It's getting hot!"),
        "idle" => ("sleep", u32::MAX, ""),
        "back" => ("wave", secs(3), "Welcome back!"),
        "code_app" => ("work", secs(6), "Coding time"),
        "design_app" => ("cheer", secs(5), "Make it pretty!"),
        "chat_app" => ("wave", secs(4), "Say hi from me"),
        "study_app" => ("read", secs(8), "Study time"),
        "game_app" => ("stunt", secs(6), "Game on!"),
        "music_app" => ("dance", secs(8), "My jam!"),
        "water" => ("wave", secs(10), "Drink some water"),
        "break" => ("wave", secs(10), "Time for a break"),
        "focus" => ("work", secs(8), "Focus for 25 min"),
        "rest" => ("dance", secs(8), "Break time!"),
        "hungry" => ("sad", secs(6), "I'm hungry"),
        "plugged" => ("zap", secs(2), "Bzzzt!"),
        "unplugged" => ("drained", secs(5), "Hey, my power!"),
        "morning" => ("yoga", secs(8), "Good morning! Stretch!"),
        "night" => ("nap", secs(20), "So sleepy..."),
        _ => return None,
    })
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Rule {
    pub event: String,
    pub act: String,
    pub say: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Meeting {
    /// "HH:MM", local time.
    pub time: String,
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    // Missing in files written by the first version, which must read as 0 to be upgraded.
    #[serde(default)]
    pub version: u32,
    pub onboarded: bool,
    pub user_name: String,
    pub role: String,
    pub skins: [String; 2],
    pub names: [String; 2],
    pub size: f64,
    pub speed: f64,
    pub two_pets: bool,
    pub sound: bool,
    pub entertain: bool,
    pub refresh_effect: bool,
    /// How often they perform on their own: "calm", "normal" or "party".
    pub pace: String,
    /// A drop at least this tall shakes the whole screen.
    pub big_drop: f64,
    /// How high a dragon cruises above the ground, counted in its own heights.
    pub flight_height: f64,
    pub water_minutes: u32,
    pub break_minutes: u32,
    pub wear: Vec<String>,
    pub rules: Vec<Rule>,
    pub meetings: Vec<Meeting>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: SETTINGS_VERSION,
            onboarded: false,
            user_name: String::new(),
            role: "other".into(),
            skins: ["boy".into(), "girl".into()],
            names: ["Momo".into(), "Pip".into()],
            size: 176.0,
            speed: 1.0,
            two_pets: true,
            sound: false,
            entertain: true,
            refresh_effect: true,
            pace: "calm".into(),
            big_drop: 300.0,
            flight_height: 3.0,
            water_minutes: 45,
            break_minutes: 60,
            wear: Vec::new(),
            rules: Vec::new(),
            meetings: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Todo {
    pub text: String,
    pub done: bool,
}

/// What the user did today, for the daily missions.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Counts {
    pub water: u32,
    pub pets: u32,
    pub feeds: u32,
    pub focus: u32,
    pub todos: u32,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Store {
    pub settings: Settings,
    pub hunger: u32,
    pub xp: u32,
    pub todos: Vec<Todo>,
    pub day: i64,
    /// Day of the last good-morning stretch.
    pub morning_day: i64,
    pub counts: Counts,
    pub claimed: Vec<String>,
}

impl Store {
    pub fn upgrade(&mut self) {
        if self.settings.version < SETTINGS_VERSION {
            let defaults = Settings::default();
            self.settings.size = defaults.size;
            self.settings.big_drop = defaults.big_drop;
            self.settings.version = SETTINGS_VERSION;
        }
    }
}

#[derive(Serialize)]
pub struct Mission {
    pub id: &'static str,
    pub text: &'static str,
    pub have: u32,
    pub need: u32,
}

#[derive(Clone, Copy)]
pub struct Rect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.left && x <= self.left + self.width && y >= self.top && y <= self.top + self.height
    }
}

/// The usable part of the screen and the windows on it.
pub struct World {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub floor: f64,
    /// Front-most window first.
    pub windows: Vec<Rect>,
    pub cursor_x: f64,
}

pub struct Pet {
    pub x: f64,
    pub y: f64,
    pub direction: f64,
    pub held: bool,
    fall_speed: f64,
    /// Height the user let go at, until the pet lands.
    dropped_from: Option<f64>,
    /// Coming down gently after flying.
    gliding: bool,
    airborne: bool,
    pub act: &'static str,
    act_ticks: u32,
    pub say: String,
    say_ticks: u32,
    target_x: Option<f64>,
    on_arrival: Option<&'static str>,
}

impl Pet {
    fn new(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            direction: 1.0,
            held: false,
            fall_speed: 0.0,
            dropped_from: None,
            gliding: false,
            airborne: false,
            act: "walk",
            act_ticks: 0,
            say: String::new(),
            say_ticks: 0,
            target_x: None,
            on_arrival: None,
        }
    }

    fn start(&mut self, act: &'static str, ticks: u32, say: &str) {
        self.gliding = false;
        self.act = act;
        self.act_ticks = ticks;
        self.say = say.to_string();
        self.say_ticks = if say.is_empty() { 0 } else { ticks.min(secs(4)) };
        self.target_x = None;
        self.on_arrival = None;
    }

    fn talk(&mut self, say: &str) {
        self.say = say.to_string();
        self.say_ticks = secs(3);
    }
}

/// The highest visible window top under the pet's feet, skipping edges hidden behind another window.
fn ledge_under(pet: &Pet, size: f64, world: &World) -> Option<Rect> {
    let centre = pet.x + size / 2.0;
    let feet = pet.y + size;
    // The pet's window is 1.5 pets tall and the OS keeps it inside the usable screen.
    let lowest_usable_top = world.top + size * 1.5;
    world
        .windows
        .iter()
        .enumerate()
        .filter(|(order, window)| {
            window.top >= lowest_usable_top
                && window.top < world.floor
                && feet <= window.top + 1.0
                && centre >= window.left
                && centre <= window.left + window.width
                && !world.windows[..*order]
                    .iter()
                    .any(|front| front.contains(centre, window.top))
        })
        .map(|(_, window)| *window)
        .min_by(|a, b| a.top.total_cmp(&b.top))
}

/// Runs down the speech bubble and the current act.
fn count_down(pet: &mut Pet) {
    if pet.say_ticks > 0 {
        pet.say_ticks -= 1;
        if pet.say_ticks == 0 {
            pet.say.clear();
        }
    }
    if pet.act_ticks > 0 && pet.act_ticks != u32::MAX {
        pet.act_ticks -= 1;
        if pet.act_ticks == 0 {
            // Every fight ends with a make-up hug.
            if pet.act == "zap" {
                pet.start("charged", secs(4), "Full power!");
            } else if pet.act == "fight" {
                pet.start("hug", secs(4), "Sorry!");
            } else {
                pet.act = "walk";
            }
        }
    }
}

/// How high above the ground a buddy is while doing this, as a share of its size. A dragon
/// flies wherever the others would walk, and comes down low to breathe fire so it can be seen to hit.
fn hover(act: &str, flies: bool, cruise: f64) -> Option<f64> {
    match act {
        "fly" if flies => Some(cruise),
        // Someone lifted off the ground by a friend's move.
        "fly" => Some(1.0),
        "blaze" => Some(0.35),
        "special" if flies => Some(0.3),
        "walk" | "run" | "chase" if flies => Some(cruise),
        _ => None,
    }
}

/// One physics and behaviour tick. True when a drop was tall enough to shake the screen.
fn step(pet: &mut Pet, settings: &Settings, world: &World, flies: bool) -> bool {
    if pet.held {
        return false;
    }
    let size = settings.size;
    let lift = hover(pet.act, flies, settings.flight_height);
    if pet.airborne && lift.is_none() {
        pet.airborne = false;
        pet.gliding = true;
    }
    let ledge = if lift.is_some() || pet.fall_speed < 0.0 {
        None
    } else {
        ledge_under(pet, size, world)
    };
    let (floor, left, right) = match ledge {
        Some(window) => (window.top, window.left, window.left + window.width),
        None => (world.floor, world.left, world.right),
    };

    if let Some(share) = lift {
        let height = (world.floor - size * (1.0 + share)).max(world.top);
        pet.y += (height - pet.y) * 0.12;
        pet.airborne = true;
        pet.gliding = false;
        pet.fall_speed = 0.0;
        pet.dropped_from = None;
    } else if pet.gliding {
        pet.y = (pet.y + 9.0).min(floor - size);
        pet.gliding = pet.y < floor - size;
        count_down(pet);
        return false;
    } else if pet.fall_speed < 0.0 || pet.y < floor - size {
        pet.fall_speed += GRAVITY;
        pet.y = (pet.y + pet.fall_speed).max(world.top);
        if let Some(target) = pet.target_x {
            pet.x += (target - pet.x) * 0.12;
        }
        if pet.fall_speed > 0.0 && pet.y >= floor - size {
            pet.y = floor - size;
            pet.fall_speed = 0.0;
            pet.target_x = None;
            let drop = pet.dropped_from.take().map(|from| pet.y - from);
            if drop.is_some_and(|height| height >= settings.big_drop) {
                pet.start("dizzy", secs(2), "Ouch!");
                return true;
            }
        }
        return false;
    }

    if lift.is_none() {
        pet.fall_speed = 0.0;
        pet.dropped_from = None;
        pet.y = floor - size;
    }
    count_down(pet);

    let rightmost = (right - size).max(left);
    if let Some(target) = pet.target_x {
        let pace = 5.0 * settings.speed;
        let target = target.clamp(left, rightmost);
        if (target - pet.x).abs() <= pace {
            pet.x = target;
            pet.target_x = None;
            if let Some(act) = pet.on_arrival.take() {
                pet.start(act, secs(5), "");
            }
        } else {
            pet.direction = (target - pet.x).signum();
            pet.x += pace * pet.direction;
        }
        return false;
    }

    let pace = match pet.act {
        "walk" => 2.0,
        "skate" => 5.0,
        "roll" => 4.0,
        "umbrella" => 1.5,
        "run" => 6.0,
        "bike" => 7.0,
        "car" => 9.0,
        "chase" => {
            let gap = world.cursor_x - (pet.x + size / 2.0);
            if gap.abs() < size / 2.0 {
                0.0
            } else {
                pet.direction = gap.signum();
                6.0
            }
        }
        _ => 0.0,
    };
    pet.x += pace * settings.speed * pet.direction;
    if pet.x <= left {
        pet.x = left;
        pet.direction = 1.0;
    } else if pet.x >= rightmost {
        pet.x = rightmost;
        pet.direction = -1.0;
    }
    false
}

/// The drawing the page should show for a buddy.
pub fn look(pet: &Pet, size: f64, floor: f64) -> &'static str {
    if pet.held {
        if floor - (pet.y + size) > HIGH_HOLD {
            "scared"
        } else {
            "held"
        }
    } else if pet.airborne && matches!(pet.act, "walk" | "run" | "chase") {
        "fly"
    } else if pet.fall_speed < 0.0 {
        "jump"
    } else if pet.fall_speed > 0.0 {
        "falling"
    } else {
        pet.act
    }
}

fn minute_of(time: &str) -> Option<i32> {
    let (hours, minutes) = time.split_once(':')?;
    let (hours, minutes) = (hours.parse::<i32>().ok()?, minutes.parse::<i32>().ok()?);
    ((0..24).contains(&hours) && (0..60).contains(&minutes)).then_some(hours * 60 + minutes)
}

pub struct Brain {
    pub store: Store,
    pub pets: [Pet; 2],
    /// The second buddy is riding along with the first.
    pub riding: bool,
    ride: Option<&'static str>,
    scene: Option<Scene>,
    bump_wait: u32,
    queue: VecDeque<&'static str>,
    last_minute: i32,
    ticks: u32,
    random: u64,
    next_show: u32,
    water_left: u32,
    break_left: u32,
    /// Set when the charger goes in (true) or out, for the screen effect to pick up.
    pub strike: Option<bool>,
    /// (focusing, ticks left)
    pub pomodoro: Option<(bool, u32)>,
}

impl Brain {
    pub fn new(store: Store, world: &World, seed: u64) -> Self {
        let floor = world.floor - store.settings.size;
        let water_left = secs(store.settings.water_minutes * 60);
        let break_left = secs(store.settings.break_minutes * 60);
        let hello = if store.settings.user_name.is_empty() {
            "Hi there!".to_string()
        } else {
            format!("Hi {}!", store.settings.user_name)
        };
        let mut first = Pet::new(world.left + 200.0, floor);
        first.start("wave", secs(4), &hello);
        Self {
            pets: [first, Pet::new(world.right * 0.7, floor)],
            store,
            riding: false,
            ride: None,
            scene: None,
            bump_wait: 0,
            queue: VecDeque::new(),
            last_minute: -1,
            ticks: 0,
            random: seed | 1,
            next_show: secs(8),
            water_left,
            break_left,
            pomodoro: None,
            strike: None,
        }
    }

    pub fn pet_count(&self) -> usize {
        if self.store.settings.two_pets { 2 } else { 1 }
    }

    // xorshift is plenty for picking a dance.
    fn roll(&mut self, below: usize) -> usize {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        (self.random % below as u64) as usize
    }

    pub fn level(&self) -> u32 {
        1 + self.store.xp / 50
    }

    pub fn unlocked(&self) -> Vec<&'static str> {
        [("hat", 2), ("glasses", 3), ("cape", 4), ("crown", 6)]
            .into_iter()
            .filter(|(_, needed)| self.level() >= *needed)
            .map(|(item, _)| item)
            .collect()
    }

    pub fn missions(&self) -> Vec<Mission> {
        let counts = &self.store.counts;
        let mission = |id, text, have: u32, need| Mission { id, text, have: have.min(need), need };
        let by_role = match self.store.settings.role.as_str() {
            "developer" => mission("focus", "Finish 1 focus session", counts.focus, 1),
            "student" => mission("focus", "Finish 2 focus sessions", counts.focus, 2),
            "writer" => mission("focus", "Finish 1 focus session", counts.focus, 1),
            "manager" => mission("todos", "Tick off 3 to-dos", counts.todos, 3),
            "designer" => mission("todos", "Tick off 2 to-dos", counts.todos, 2),
            _ => mission("feeds", "Feed your buddy twice", counts.feeds, 2),
        };
        vec![
            mission("water", "Drink water 3 times", counts.water, 3),
            mission("pets", "Pet your buddy 5 times", counts.pets, 5),
            by_role,
        ]
    }

    fn reward_missions(&mut self) {
        let finished: Vec<&str> = self
            .missions()
            .iter()
            .filter(|mission| mission.have >= mission.need)
            .map(|mission| mission.id)
            .collect();
        for id in finished {
            if !self.store.claimed.iter().any(|claimed| claimed == id) {
                self.store.claimed.push(id.to_string());
                self.store.xp += 30;
                self.pets[0].start("cheer", secs(4), "Mission complete! +30 XP");
            }
        }
    }

    /// Called before anything else takes over, so a story or a ride never carries on half way.
    fn end_ride(&mut self) {
        if self.scene.take().is_some() {
            for pet in &mut self.pets {
                pet.start("walk", 0, "");
            }
        }
        self.ride = None;
        if !self.riding {
            return;
        }
        self.riding = false;
        let size = self.store.settings.size;
        let (x, y, direction) = (self.pets[0].x, self.pets[0].y, self.pets[0].direction);
        let second = &mut self.pets[1];
        second.start("walk", 0, "That was fun!");
        second.say_ticks = secs(2);
        second.x = (x - direction * size * 0.7).max(0.0);
        second.y = y;
    }

    fn say_all(&mut self, act: &'static str, ticks: u32, say: &str) {
        self.end_ride();
        for index in 0..self.pet_count() {
            // Only the first buddy talks, so two bubbles never say the same thing.
            self.pets[index].start(act, ticks, if index == 0 { say } else { "" });
        }
    }

    pub fn react(&mut self, event: &str) {
        let Some((mut act, ticks, mut say)) = default_reaction(event) else {
            return;
        };
        let rule = self.store.settings.rules.iter().find(|rule| rule.event == event).cloned();
        if let Some(rule) = &rule {
            act = ACTS.iter().find(|known| **known == rule.act).copied().unwrap_or(act);
            say = &rule.say;
        }
        if matches!(event, "done" | "commit" | "pass") {
            self.store.xp += 5;
        }
        match event {
            "plugged" => self.strike = Some(true),
            "unplugged" => self.strike = Some(false),
            _ => {}
        }
        self.say_all(act, ticks, say);
    }

    pub fn sleeping(&self) -> bool {
        self.pets[0].act == "sleep" && self.pets[0].act_ticks == u32::MAX
    }

    pub fn set_idle(&mut self, idle_seconds: f64) {
        if idle_seconds >= 300.0 {
            self.break_left = secs(self.store.settings.break_minutes * 60);
            if !self.sleeping() {
                self.react("idle");
            }
        } else if idle_seconds < 3.0 && self.sleeping() {
            self.react("back");
        }
    }

    /// Local date and time, for the daily missions and meeting reminders.
    pub fn set_clock(&mut self, day: i64, minute: i32) {
        if day != self.store.day {
            self.store.day = day;
            self.store.counts = Counts::default();
            self.store.claimed.clear();
        }
        if minute == self.last_minute {
            return;
        }
        self.last_minute = minute;
        let hour = minute / 60;
        if (6..11).contains(&hour) && self.store.morning_day != day {
            self.store.morning_day = day;
            self.react("morning");
        } else if !(5..23).contains(&hour) && minute % 10 == 0 && !self.sleeping() {
            self.react("night");
        }
        let due = self.store.settings.meetings.iter().find_map(|meeting| {
            let at = minute_of(&meeting.time)?;
            if at - 5 == minute {
                Some(format!("In 5 min: {}", meeting.text))
            } else if at == minute {
                Some(format!("Now: {}", meeting.text))
            } else {
                None
            }
        });
        if let Some(say) = due {
            self.say_all("alert", secs(20), &say);
        }
    }

    pub fn feed(&mut self) {
        self.end_ride();
        self.store.hunger = self.store.hunger.saturating_sub(40);
        self.store.xp += 10;
        self.store.counts.feeds += 1;
        for index in 0..self.pet_count() {
            self.pets[index].start("eat", secs(4), if index == 0 { "Yum!" } else { "" });
        }
        self.reward_missions();
    }

    pub fn drank_water(&mut self) {
        self.water_left = secs(self.store.settings.water_minutes * 60);
        self.store.counts.water += 1;
        self.say_all("cheer", secs(3), "Stay fresh!");
        self.reward_missions();
    }

    pub fn finish_todos(&mut self, newly_done: u32) {
        self.store.counts.todos += newly_done;
        if newly_done > 0 {
            self.say_all("cheer", secs(3), "Task done!");
        }
        self.reward_missions();
    }

    pub fn poke(&mut self, index: usize) {
        self.end_ride();
        self.store.xp += 1;
        self.store.counts.pets += 1;
        self.pets[index].start("love", secs(2), "Hehe!");
        self.reward_missions();
    }

    pub fn toggle_pomodoro(&mut self) {
        if self.pomodoro.take().is_none() {
            self.pomodoro = Some((true, secs(25 * 60)));
            self.react("focus");
        } else {
            self.say_all("walk", 0, "");
            self.pets[0].talk("Focus stopped");
        }
    }

    pub fn grab(&mut self, index: usize, held: bool) {
        if held {
            self.end_ride();
            self.pets[index].start("walk", 0, "");
        }
        let pet = &mut self.pets[index];
        pet.airborne = false;
        if !held && pet.held {
            pet.dropped_from = Some(pet.y);
        }
        pet.held = held;
        pet.fall_speed = 0.0;
    }

    pub fn apply_settings(&mut self, mut settings: Settings) {
        settings.version = SETTINGS_VERSION;
        // A changed reminder time starts counting from now.
        if settings.water_minutes != self.store.settings.water_minutes {
            self.water_left = secs(settings.water_minutes * 60);
        }
        if settings.break_minutes != self.store.settings.break_minutes {
            self.break_left = secs(settings.break_minutes * 60);
        }
        if !settings.two_pets {
            self.end_ride();
        }
        self.store.settings = settings;
    }

    /// Both walk to the middle, then do the act facing each other.
    fn duet(&mut self, act: &'static str) {
        self.end_ride();
        let size = self.store.settings.size;
        let gap = match act {
            "hug" => 0.22,
            // Far enough apart that the flame reaches the other one without covering it.
            "special" => 0.4,
            _ => 0.34,
        };
        let middle = (self.pets[0].x + self.pets[1].x) / 2.0;
        let first_is_left = self.pets[0].x <= self.pets[1].x;
        for (index, pet) in self.pets.iter_mut().enumerate() {
            let left_side = (index == 0) == first_is_left;
            pet.start("walk", 0, "");
            pet.target_x = Some(middle + if left_side { -size * gap } else { size * gap });
            pet.on_arrival = Some(act);
        }
    }

    /// Both buddies walk into place, then the chosen one's story plays.
    fn signature(&mut self, wanted: usize) {
        self.end_ride();
        let actor = wanted.min(self.pet_count() - 1);
        let script = script(&self.store.settings.skins[actor]);
        if self.pet_count() < 2 {
            self.pets[0].start("special", secs(6), script.opening);
            return;
        }
        let size = self.store.settings.size;
        let middle = (self.pets[0].x + self.pets[1].x) / 2.0;
        let first_is_left = self.pets[0].x <= self.pets[1].x;
        for (index, pet) in self.pets.iter_mut().enumerate() {
            let left_side = (index == 0) == first_is_left;
            pet.start("walk", 0, "");
            // Far enough apart that a flame or spear reaches the friend without covering it.
            pet.target_x = Some(middle + if left_side { -size * 0.4 } else { size * 0.4 });
        }
        self.scene = Some(Scene { actor, stage: 0, ticks_left: secs(8), script });
    }

    fn run_scene(&mut self, world: &World) {
        let Some(mut scene) = self.scene.take() else {
            return;
        };
        let (actor, friend) = (scene.actor, 1 - scene.actor);
        let (chaser, runner) = match scene.script.chase {
            Chase::Friend => (friend, actor),
            _ => (actor, friend),
        };
        let size = self.store.settings.size;
        let speed = self.store.settings.speed;
        scene.ticks_left = scene.ticks_left.saturating_sub(1);
        let in_place = scene.stage == 0 && self.pets.iter().all(|pet| pet.target_x.is_none());
        // The chase shows for a while before the chaser is allowed to catch up.
        let long_enough = scene.ticks_left < CHASE_TICKS - secs(3);
        let caught = scene.stage == 2
            && long_enough
            && (self.pets[runner].x - self.pets[chaser].x).abs() <= size * 0.75;
        if in_place || caught || scene.ticks_left == 0 {
            scene.stage += 1;
            if scene.stage == 2 && scene.script.chase == Chase::No {
                scene.stage = 3;
            }
            // Long enough that nothing expires by itself; the next stage replaces it.
            let held = secs(30);
            match scene.stage {
                1 => {
                    let toward = if self.pets[friend].x >= self.pets[actor].x { 1.0 } else { -1.0 };
                    self.pets[actor].start("special", held, scene.script.opening);
                    self.pets[friend].start(scene.script.reaction.0, held, scene.script.reaction.1);
                    self.pets[actor].direction = toward;
                    self.pets[friend].direction = -toward;
                    scene.ticks_left = secs(3);
                }
                2 => {
                    // A dragon never runs: it flies, whichever side of the chase it is on.
                    let skins = &self.store.settings.skins;
                    // A chasing dragon keeps breathing fire.
                    let chase_act = if skins[chaser] == "dragon" { "blaze" } else { "hunt" };
                    let flee_act = if skins[runner] == "dragon" { "fly" } else { "flee" };
                    let away = if self.pets[runner].x >= self.pets[chaser].x { 1.0 } else { -1.0 };
                    self.pets[chaser].start(chase_act, held, "Come back!");
                    self.pets[runner].start(flee_act, held, "Nooo!");
                    self.pets[runner].direction = away;
                    scene.ticks_left = CHASE_TICKS;
                }
                3 => {
                    self.pets[actor].start(scene.script.ending.0, held, scene.script.ending.1);
                    self.pets[friend].start(scene.script.reply.0, held, scene.script.reply.1);
                    scene.ticks_left = secs(4);
                }
                _ => {
                    for pet in &mut self.pets {
                        pet.start("walk", 0, "");
                    }
                    return;
                }
            }
        }
        let rightmost = (world.right - size).max(world.left);
        let gap = self.pets[friend].x - self.pets[actor].x;
        let toward = if gap >= 0.0 { 1.0 } else { -1.0 };
        match scene.stage {
            // A rolling friend rolls away; everyone else looks at whoever is doing the move.
            1 => {
                let rolling = self.pets[friend].act == "roll";
                self.pets[actor].direction = toward;
                self.pets[friend].direction = if rolling { toward } else { -toward };
            }
            2 => {
                let chase_gap = self.pets[runner].x - self.pets[chaser].x;
                let away = if chase_gap >= 0.0 { 1.0 } else { -1.0 };
                // A runner that reaches the edge is cornered there rather than running back.
                let fled = self.pets[runner].x + 5.0 * speed * away;
                self.pets[runner].x = fled.clamp(world.left, rightmost);
                self.pets[runner].direction = away;
                let catching_up = scene.ticks_left < CHASE_TICKS - secs(3);
                let pace = if chase_gap.abs() <= size * 0.7 {
                    0.0
                } else if catching_up {
                    11.0
                } else {
                    5.0
                };
                self.pets[chaser].x += pace * speed * away;
                self.pets[chaser].direction = away;
            }
            // The ending is played close together, face to face.
            3 => {
                let hugging = self.pets[actor].act == "hug" || self.pets[friend].act == "hug";
                let close = size * if hugging { 0.42 } else { 0.8 };
                if gap.abs() > close {
                    let step = (6.0 * speed).min((gap.abs() - close) / 2.0);
                    self.pets[actor].x += step * toward;
                    self.pets[friend].x -= step * toward;
                }
                self.pets[actor].direction = toward;
                self.pets[friend].direction = -toward;
            }
            _ => {}
        }
        self.scene = Some(scene);
    }

    /// The first buddy waits while the second runs over and hops on.
    fn ride_together(&mut self, act: &'static str) {
        self.end_ride();
        self.ride = Some(act);
        self.pets[0].start("wave", secs(12), "Hop on!");
        let x = self.pets[0].x;
        let second = &mut self.pets[1];
        second.start("walk", 0, "Wait for me!");
        second.say_ticks = secs(2);
        second.target_x = Some(x);
        second.on_arrival = Some("board");
    }

    fn climbable(&self, index: usize, world: &World) -> Option<Rect> {
        let size = self.store.settings.size;
        let feet = self.pets[index].y + size;
        world.windows.iter().copied().find(|window| {
            window.top >= world.top + size * 1.5 && window.top < feet - 20.0 && window.width >= size
        })
    }

    /// Jump on to the top of the front-most window that is above the buddy.
    fn climb(&mut self, index: usize, world: &World) -> bool {
        let size = self.store.settings.size;
        let feet = self.pets[index].y + size;
        let Some(window) = self.climbable(index, world) else {
            return false;
        };
        let pet = &mut self.pets[index];
        pet.start("walk", 0, "Up we go!");
        pet.say_ticks = secs(2);
        pet.target_x = Some(pet.x.clamp(window.left, window.left + window.width - size));
        // Enough upward speed to clear the edge by a few points under this gravity.
        pet.fall_speed = -(2.0 * (feet - window.top + 30.0).sqrt() + 1.0);
        true
    }

    pub fn trick(&mut self, name: &str, world: &World) {
        let two = self.pet_count() == 2;
        if name == "climb" {
            self.end_ride();
            if !self.climb(0, world) {
                self.pets[0].start("sad", secs(3), "No window to climb");
            }
            return;
        }
        // The dashboard can preview these without touching the charger.
        if name == "zap" || name == "drained" {
            self.react(if name == "zap" { "plugged" } else { "unplugged" });
            return;
        }
        if name == "special" || name == "special2" {
            self.signature(usize::from(name == "special2"));
            return;
        }
        if let Some(act) = DUOS.iter().find(|known| **known == name) {
            if two {
                self.duet(act);
            } else {
                self.pets[0].start("love", secs(4), "I need a friend");
            }
            return;
        }
        let Some(act) = ACTS.iter().find(|known| **known == name).copied() else {
            return;
        };
        if two && RIDES.contains(&act) {
            self.ride_together(act);
        } else if two && matches!(act, "dance" | "sing") {
            self.duet(act);
        } else {
            self.end_ride();
            let say = match act {
                "stunt" => "Watch this!",
                "bike" => "Ring ring!",
                "car" => "Vroom vroom!",
                "swing" => "Wheee!",
                "skate" => "Coming through!",
                "balloon" => "I can fly!",
                "read" => "Ooh, a good part",
                "run" => "Zoom!",
                "love" => "You're the best",
                "chase" => "I'll catch you!",
                "roll" => "Wheee, rolling!",
                "bamboo" => "Nom nom",
                "guitar" => "This one's for you",
                "kite" => "Look how high!",
                "umbrella" => "Drip drop",
                "fish" => "Shh... fishing",
                "football" => "Watch my skills",
                "yoga" => "Breathe in...",
                "coffee" => "Coffee break",
                "bubbles" => "Bubbles!",
                "cake" => "Cake time!",
                _ => "",
            };
            self.pets[0].start(act, secs(6), say);
        }
    }

    /// Show every act one after another.
    pub fn play_all(&mut self) {
        self.queue = ACTS
            .iter()
            .chain(DUOS)
            .copied()
            .filter(|act| !matches!(*act, "walk" | "scared" | "alert" | "sad"))
            .chain(["climb"])
            .collect();
    }

    pub fn focusing(&self) -> bool {
        matches!(self.pomodoro, Some((true, _)))
    }

    /// Jump on to the window that just came to the front, if the first buddy has nothing to do.
    pub fn hop_to_front(&mut self, world: &World) {
        if self.free() && !self.focusing() && self.climbable(0, world).is_some() {
            self.climb(0, world);
        }
    }

    /// Nothing is going on, so a new show may start.
    fn free(&self) -> bool {
        self.ride.is_none()
            && self.scene.is_none()
            && self.pets[..self.pet_count()].iter().all(|pet| {
                !pet.held && pet.act == "walk" && pet.target_x.is_none() && pet.fall_speed == 0.0
            })
    }

    fn entertain(&mut self, world: &World) {
        if !self.store.settings.entertain || self.focusing() || !self.free() {
            return;
        }
        if self.next_show > 0 {
            self.next_show -= 1;
            return;
        }
        let (shortest, spread) = match self.store.settings.pace.as_str() {
            "party" => (2, 4),
            "normal" => (6, 12),
            _ => (30, 30),
        };
        self.next_show = secs(shortest + self.roll(spread) as u32);
        const SOLO: &[&str] = &[
            "dance", "sing", "stunt", "bike", "car", "swing", "skate", "balloon", "read", "run",
            "sit", "wave", "love", "climb", "chase", "roll", "bamboo", "nap", "guitar", "kite",
            "umbrella", "fish", "football", "yoga", "coffee", "bubbles", "cake", "special",
            "special", "special",
        ];
        const TOGETHER: &[&str] =
            &["fight", "hug", "highfive", "dance", "sing", "bike", "car", "swing"];
        let together = self.pet_count() == 2 && self.roll(2) == 0;
        let list = if together { TOGETHER } else { SOLO };
        let mut choice = list[self.roll(list.len())];
        // With no window to jump on to, do a stunt instead of complaining about it.
        if choice == "climb" && self.climbable(0, world).is_none() {
            choice = "stunt";
        }
        if !together && self.pet_count() == 2 {
            // The second buddy does its own thing while the first one performs.
            let other = ["sit", "wave", "stunt", "read", "run"][self.roll(5)];
            self.pets[1].start(other, secs(5), "");
            if RIDES.contains(&choice) || matches!(choice, "dance" | "sing") {
                self.pets[0].start(ACTS.iter().find(|act| **act == choice).unwrap_or(&"dance"), secs(6), "");
                return;
            }
        }
        // Take turns, so both characters get to tell their story.
        if choice == "special" && self.roll(2) == 1 {
            choice = "special2";
        }
        self.trick(choice, world);
    }

    fn timers(&mut self) {
        self.ticks = self.ticks.wrapping_add(1);
        let (water, rest) = (self.store.settings.water_minutes, self.store.settings.break_minutes);
        let quiet = self.focusing();
        if water > 0 && !quiet {
            self.water_left = self.water_left.saturating_sub(1);
            if self.water_left == 0 {
                self.water_left = secs(water * 60);
                self.react("water");
            }
        }
        if rest > 0 && !quiet {
            self.break_left = self.break_left.saturating_sub(1);
            if self.break_left == 0 {
                self.break_left = secs(rest * 60);
                self.react("break");
            }
        }
        if self.ticks % secs(120) == 0 {
            self.store.hunger = (self.store.hunger + 1).min(100);
        }
        if !quiet && self.store.hunger >= 80 && self.ticks % secs(300) == 0 {
            self.react("hungry");
        }
        if let Some((focusing, left)) = self.pomodoro {
            if left > 1 {
                self.pomodoro = Some((focusing, left - 1));
            } else if focusing {
                self.pomodoro = Some((false, secs(5 * 60)));
                self.store.counts.focus += 1;
                self.react("rest");
                self.reward_missions();
            } else {
                self.pomodoro = None;
                self.react("done");
            }
        }
    }

    /// Returns the buddies that just hit the ground hard.
    pub fn tick(&mut self, world: &World) -> Vec<usize> {
        self.timers();
        if self.free() && !self.queue.is_empty() {
            if let Some(name) = self.queue.pop_front() {
                self.trick(name, world);
            }
        } else {
            self.entertain(world);
        }

        let count = self.pet_count();
        let riding = self.riding;
        let settings = &self.store.settings;
        let crashed = self.pets[..count]
            .iter_mut()
            .enumerate()
            .filter(|(index, _)| !(riding && *index == 1))
            .filter_map(|(index, pet)| {
                step(pet, settings, world, settings.skins[index] == "dragon").then_some(index)
            })
            .collect();

        self.run_ride();
        self.run_scene(world);
        if count == 2 && !self.riding {
            self.run_pair();
        }
        if self.pets[0].act == "sing" && self.pets[0].say.is_empty() {
            let line = SONGS[self.roll(SONGS.len())];
            self.pets[0].talk(line);
        }
        crashed
    }

    fn run_ride(&mut self) {
        let Some(act) = self.ride else {
            return;
        };
        if !self.riding {
            if self.pets[1].act == "board" {
                self.riding = true;
                let say = match act {
                    "car" => "Road trip!",
                    "swing" => "Push me higher!",
                    _ => "Hold on tight!",
                };
                self.pets[0].start(act, secs(9), say);
            } else if self.pets[1].on_arrival != Some("board") {
                self.ride = None;
            }
        }
        if self.riding {
            if self.pets[0].act == act {
                (self.pets[1].x, self.pets[1].y) = (self.pets[0].x, self.pets[0].y);
            } else {
                self.end_ride();
            }
        }
    }

    /// Facing, hugging and bumping into each other.
    fn run_pair(&mut self) {
        // A story places and turns the buddies itself.
        if self.scene.is_some() {
            self.bump_wait = secs(8);
            return;
        }
        let size = self.store.settings.size;
        let gap = self.pets[1].x - self.pets[0].x;
        let level = (self.pets[1].y - self.pets[0].y).abs() < 10.0;
        let settled = self.pets.iter().all(|pet| pet.target_x.is_none() && !pet.held);
        let together = |act: &str| {
            matches!(act, "fight" | "hug" | "highfive" | "dance" | "sing" | "special" | "singed")
        };

        if settled && self.pets.iter().all(|pet| together(pet.act)) && gap != 0.0 {
            self.pets[0].direction = gap.signum();
            self.pets[1].direction = -gap.signum();
            // A hug needs them close.
            if self.pets.iter().all(|pet| pet.act == "hug") && gap.abs() > size * 0.45 {
                self.pets[0].x += 3.0 * gap.signum();
                self.pets[1].x -= 3.0 * gap.signum();
            }
        }

        // They stand close after a hug or dance, which must not count as walking into each other.
        if self.pets.iter().any(|pet| together(pet.act)) {
            self.bump_wait = secs(8);
            return;
        }
        if self.bump_wait > 0 {
            self.bump_wait -= 1;
            return;
        }
        let moving = |act: &str| matches!(act, "walk" | "run" | "skate" | "chase");
        let collided = settled
            && level
            && gap.abs() < size * 0.45
            && self.pets.iter().all(|pet| moving(pet.act) && pet.fall_speed == 0.0);
        if collided {
            self.bump_wait = secs(8);
            let away = if gap >= 0.0 { -1.0 } else { 1.0 };
            self.pets[0].start("bonk", secs(1), "Bonk!");
            self.pets[1].start("bonk", secs(1), "Ouch!");
            self.pets[0].direction = away;
            self.pets[1].direction = -away;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Rect = Rect { left: 100.0, top: 500.0, width: 700.0, height: 300.0 };
    const SIZE: f64 = 176.0;

    fn world(windows: Vec<Rect>) -> World {
        World { left: 0.0, right: 1500.0, top: 30.0, floor: 900.0, windows, cursor_x: 0.0 }
    }

    fn brain() -> Brain {
        let mut store = Store::default();
        store.settings.entertain = false;
        store.settings.water_minutes = 0;
        store.settings.break_minutes = 0;
        let mut brain = Brain::new(store, &world(vec![]), 7);
        brain.pets[0].start("walk", 0, "");
        brain
    }

    fn run(brain: &mut Brain, world: &World, ticks: u32) -> Vec<usize> {
        (0..ticks).flat_map(|_| brain.tick(world)).collect()
    }

    /// Ticks until the test passes, or fails after a minute of pet time.
    fn until(brain: &mut Brain, world: &World, done: impl Fn(&Brain) -> bool) {
        for _ in 0..secs(60) {
            brain.tick(world);
            if done(brain) {
                return;
            }
        }
        panic!("it never happened");
    }

    fn drop_from(brain: &mut Brain, x: f64, y: f64) {
        brain.grab(0, true);
        brain.pets[0].x = x;
        brain.pets[0].y = y;
        brain.grab(0, false);
    }

    #[test]
    fn dropped_above_a_window_lands_on_it() {
        let mut brain = brain();
        brain.store.settings.two_pets = false;
        drop_from(&mut brain, 200.0, 100.0);
        run(&mut brain, &world(vec![WINDOW]), 300);
        assert_eq!(brain.pets[0].y, WINDOW.top - SIZE);
    }

    #[test]
    fn edge_hidden_behind_another_window_is_not_a_ledge() {
        let mut brain = brain();
        brain.store.settings.two_pets = false;
        let cover = Rect { left: 0.0, top: 350.0, width: 1500.0, height: 600.0 };
        drop_from(&mut brain, 200.0, 40.0);
        run(&mut brain, &world(vec![cover, WINDOW]), 300);
        assert_eq!(brain.pets[0].y, cover.top - SIZE);
    }

    #[test]
    fn only_a_tall_drop_shakes_the_screen() {
        let mut tall = brain();
        drop_from(&mut tall, 200.0, 100.0);
        assert_eq!(run(&mut tall, &world(vec![]), 100), [0]);

        let mut short = brain();
        drop_from(&mut short, 200.0, 600.0);
        assert!(run(&mut short, &world(vec![]), 100).is_empty());
    }

    #[test]
    fn scared_only_when_held_high() {
        let mut brain = brain();
        brain.grab(0, true);
        brain.pets[0].y = 100.0;
        assert_eq!(look(&brain.pets[0], SIZE, 900.0), "scared");
        brain.pets[0].y = 600.0;
        assert_eq!(look(&brain.pets[0], SIZE, 900.0), "held");
    }

    #[test]
    fn climb_jumps_up_on_to_a_window() {
        let mut brain = brain();
        brain.store.settings.two_pets = false;
        let world = world(vec![WINDOW]);
        brain.trick("climb", &world);
        run(&mut brain, &world, 200);
        assert_eq!(brain.pets[0].y, WINDOW.top - SIZE);
    }

    #[test]
    fn a_fight_is_face_to_face_and_ends_in_a_hug() {
        let mut brain = brain();
        let world = world(vec![]);
        brain.trick("fight", &world);
        until(&mut brain, &world, |b| b.pets.iter().all(|pet| pet.act == "fight"));
        brain.tick(&world);
        assert_eq!(brain.pets[0].direction, -brain.pets[1].direction);
        until(&mut brain, &world, |b| b.pets.iter().all(|pet| pet.act == "hug"));
        for _ in 0..secs(7) {
            brain.tick(&world);
            assert_ne!(brain.pets[0].act, "bonk");
        }
    }

    #[test]
    fn the_second_buddy_runs_over_and_rides_along() {
        let mut brain = brain();
        let world = world(vec![]);
        brain.trick("bike", &world);
        until(&mut brain, &world, |b| b.riding);
        brain.tick(&world);
        assert_eq!(brain.pets[0].act, "bike");
        assert_eq!(brain.pets[1].x, brain.pets[0].x);
        until(&mut brain, &world, |b| !b.riding);
    }

    #[test]
    fn grabbing_the_driver_ends_the_ride() {
        let mut brain = brain();
        let world = world(vec![]);
        brain.trick("car", &world);
        until(&mut brain, &world, |b| b.riding);
        brain.grab(0, true);
        assert!(!brain.riding);
    }

    #[test]
    fn walking_into_each_other_bumps_once() {
        let mut brain = brain();
        let world = world(vec![]);
        brain.pets[0].x = 500.0;
        brain.pets[1].x = 540.0;
        brain.tick(&world);
        assert_eq!(brain.pets[0].act, "bonk");
        assert_eq!(brain.pets[0].direction, -1.0);
        run(&mut brain, &world, secs(2));
        assert_eq!(brain.pets[0].act, "walk");
    }

    #[test]
    fn play_all_shows_every_act() {
        let mut brain = brain();
        let world = world(vec![WINDOW]);
        brain.play_all();
        let mut wanted: Vec<&str> = brain.queue.iter().copied().filter(|act| *act != "climb").collect();
        for _ in 0..secs(600) {
            brain.tick(&world);
            wanted.retain(|act| *act != brain.pets[0].act);
        }
        assert_eq!((brain.queue.len(), wanted), (0, Vec::new()));
    }

    #[test]
    fn a_user_rule_replaces_the_default_reaction() {
        let mut brain = brain();
        brain.store.settings.rules =
            vec![Rule { event: "fail".into(), act: "dance".into(), say: "Again!".into() }];
        brain.react("fail");
        assert_eq!((brain.pets[0].act, brain.pets[0].say.as_str()), ("dance", "Again!"));
    }

    #[test]
    fn focus_keeps_the_buddies_quiet() {
        let mut brain = brain();
        brain.store.settings.entertain = true;
        brain.store.settings.pace = "party".into();
        brain.store.settings.water_minutes = 1;
        brain.toggle_pomodoro();
        let world = world(vec![]);
        brain.pets[0].start("walk", 0, "");
        brain.pets[1].start("walk", 0, "");
        brain.bump_wait = secs(600);
        for _ in 0..secs(120) {
            brain.tick(&world);
            assert_eq!(brain.pets[0].act, "walk");
        }
    }

    #[test]
    fn good_morning_once_a_day_and_sleepy_at_night() {
        let mut brain = brain();
        brain.set_clock(1, 8 * 60);
        assert_eq!(brain.pets[0].act, "yoga");
        brain.pets[0].start("walk", 0, "");
        brain.set_clock(1, 9 * 60);
        assert_eq!(brain.pets[0].act, "walk");
        brain.set_clock(1, 23 * 60 + 10);
        assert_eq!(brain.pets[0].act, "nap");
    }

    #[test]
    fn hops_on_to_a_window_that_comes_to_the_front() {
        let mut brain = brain();
        brain.store.settings.two_pets = false;
        let world = world(vec![WINDOW]);
        brain.hop_to_front(&world);
        run(&mut brain, &world, 200);
        assert_eq!(brain.pets[0].y, WINDOW.top - SIZE);
    }

    fn pair(first: &str, second: &str) -> Brain {
        let mut brain = brain();
        brain.store.settings.skins = [first.into(), second.into()];
        brain
    }

    #[test]
    fn a_dragon_burns_its_friend_then_chases_it_in_the_air() {
        let mut brain = pair("panda", "dragon");
        let world = world(vec![]);
        brain.trick("special2", &world);
        until(&mut brain, &world, |b| b.pets[1].act == "special" && b.pets[0].act == "singed");
        assert_eq!(brain.pets[0].direction, -brain.pets[1].direction);
        until(&mut brain, &world, |b| b.pets[1].act == "blaze" && b.pets[0].act == "flee");
        until(&mut brain, &world, |b| b.pets[1].act == "love" && b.pets[0].act == "sad");
        until(&mut brain, &world, |b| b.scene.is_none() && b.pets[0].act == "walk");
    }

    #[test]
    fn a_boy_chases_a_dragon_that_flies_away() {
        let mut brain = pair("boy", "dragon");
        let world = world(vec![]);
        brain.trick("special", &world);
        until(&mut brain, &world, |b| b.pets[0].act == "hunt" && b.pets[1].act == "fly");
        run(&mut brain, &world, secs(2));
        assert!(brain.pets[1].y < world.floor - SIZE - 100.0);
        until(&mut brain, &world, |b| b.scene.is_none());
        run(&mut brain, &world, secs(3));
        // With the story over, the dragon takes off again instead of walking.
        assert!(brain.pets[1].y < world.floor - SIZE - 100.0);
    }

    #[test]
    fn every_character_has_its_own_story_that_ends() {
        let mut openings = Vec::new();
        for skin in SKINS {
            assert!(!openings.contains(&script(skin).opening), "{skin} repeats a story");
            openings.push(script(skin).opening);
            let mut brain = pair(skin, "panda");
            let world = world(vec![]);
            brain.trick("special", &world);
            until(&mut brain, &world, |b| b.pets[0].act == "special");
            until(&mut brain, &world, |b| b.scene.is_none());
        }
    }

    fn gap(brain: &Brain) -> f64 {
        (brain.pets[1].x - brain.pets[0].x).abs()
    }

    #[test]
    fn a_kicked_friend_rolls_away() {
        let mut brain = pair("panda", "cat");
        let world = world(vec![]);
        brain.trick("special", &world);
        until(&mut brain, &world, |b| b.pets[1].act == "roll");
        let before = gap(&brain);
        run(&mut brain, &world, secs(2));
        assert!(gap(&brain) > before + 50.0);
    }

    #[test]
    fn a_floating_friend_stays_where_it_is() {
        let mut brain = pair("girl", "cat");
        let world = world(vec![]);
        brain.trick("special", &world);
        until(&mut brain, &world, |b| b.pets[1].act == "fly");
        let held_at = brain.pets[1].x;
        run(&mut brain, &world, secs(2));
        assert_eq!(brain.pets[1].x, held_at);
        assert!(brain.pets[1].y < world.floor - SIZE - 50.0);
    }

    #[test]
    fn every_ending_is_close_and_face_to_face() {
        for (skin, friend) in SKINS.iter().flat_map(|skin| [(*skin, "panda"), (*skin, "dragon")]) {
            let mut brain = pair(skin, friend);
            let world = world(vec![]);
            let ending = script(skin).ending.0;
            brain.trick("special", &world);
            until(&mut brain, &world, |b| b.scene.as_ref().is_some_and(|scene| scene.stage == 3));
            run(&mut brain, &world, secs(3));
            assert!(gap(&brain) <= SIZE * 0.85, "{skin} and {friend} end {} apart", gap(&brain));
            assert_eq!(brain.pets[0].direction, -brain.pets[1].direction, "{skin} and {friend}");
            assert_eq!(look(&brain.pets[0], SIZE, world.floor), ending, "{skin} and {friend}");
            assert_eq!(brain.pets[1].y, world.floor - SIZE, "{skin} and {friend} is still in the air");
        }
    }

    #[test]
    fn a_dragon_flies_instead_of_walking_and_never_crashes() {
        let mut brain = pair("dragon", "panda");
        let world = world(vec![]);
        run(&mut brain, &world, secs(2));
        assert!(brain.pets[0].y < world.floor - SIZE - 100.0);
        assert_eq!(look(&brain.pets[0], SIZE, world.floor), "fly");
        let before = brain.pets[0].x;
        run(&mut brain, &world, secs(1));
        assert_ne!(brain.pets[0].x, before);
        drop_from(&mut brain, 300.0, 40.0);
        assert!(run(&mut brain, &world, secs(2)).is_empty());
        assert_eq!(look(&brain.pets[0], SIZE, world.floor), "fly");
    }

    #[test]
    fn grabbing_a_buddy_ends_the_story_for_both() {
        let mut brain = pair("dragon", "girl");
        let world = world(vec![]);
        brain.trick("special", &world);
        until(&mut brain, &world, |b| b.pets[1].act == "flee");
        brain.grab(0, true);
        assert!(brain.scene.is_none());
        assert_eq!(brain.pets[1].act, "walk");
    }

    #[test]
    fn plugging_in_shocks_then_powers_up_and_unplugging_drains() {
        let mut brain = brain();
        let world = world(vec![]);
        brain.react("plugged");
        assert_eq!((brain.strike.take(), brain.pets[0].act, brain.pets[1].act), (Some(true), "zap", "zap"));
        run(&mut brain, &world, secs(3));
        assert_eq!((brain.pets[0].act, brain.pets[1].act), ("charged", "charged"));
        brain.react("unplugged");
        assert_eq!((brain.strike, brain.pets[0].act), (Some(false), "drained"));
    }

    #[test]
    fn sleeps_when_idle_and_wakes_on_input() {
        let mut brain = brain();
        brain.set_idle(400.0);
        assert!(brain.sleeping());
        brain.set_idle(1.0);
        assert_eq!(brain.pets[0].act, "wave");
    }

    #[test]
    fn a_meeting_warns_five_minutes_early() {
        let mut brain = brain();
        brain.store.settings.meetings = vec![Meeting { time: "15:00".into(), text: "Sync".into() }];
        brain.set_clock(1, 14 * 60 + 55);
        assert_eq!(brain.pets[0].say, "In 5 min: Sync");
    }

    #[test]
    fn a_finished_mission_pays_once_a_day() {
        let mut brain = brain();
        brain.set_clock(1, 0);
        for _ in 0..4 {
            brain.drank_water();
        }
        assert_eq!(brain.store.xp, 30);
        brain.set_clock(2, 0);
        assert_eq!(brain.store.counts.water, 0);
    }

    #[test]
    fn old_settings_get_the_bigger_size() {
        let mut store: Store =
            serde_json::from_str(r#"{"settings":{"size":128.0,"big_drop":450.0},"xp":5}"#).unwrap();
        store.upgrade();
        assert_eq!((store.settings.size, store.settings.big_drop, store.xp), (176.0, 300.0, 5));
    }

    #[test]
    fn a_new_reminder_time_counts_from_when_it_was_saved() {
        let mut brain = brain();
        let mut settings = brain.store.settings.clone();
        settings.water_minutes = 1;
        brain.apply_settings(settings);
        run(&mut brain, &world(vec![]), secs(60));
        assert_eq!(brain.pets[0].say, "Drink some water");
    }

    #[test]
    fn pomodoro_moves_from_focus_to_rest_to_done() {
        let mut brain = brain();
        brain.toggle_pomodoro();
        let world = world(vec![]);
        run(&mut brain, &world, secs(25 * 60));
        assert!(matches!(brain.pomodoro, Some((false, _))));
        assert_eq!(brain.store.counts.focus, 1);
        run(&mut brain, &world, secs(5 * 60));
        assert!(brain.pomodoro.is_none());
    }
}
