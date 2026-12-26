//! What the buddies do. No windows or OS calls here, so all of it can be unit tested.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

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
    "bubbles", "cake", "special", "zap", "drained", "plane", "boat",
];
/// Acts that need both buddies.
pub const DUOS: &[&str] = &["fight", "hug", "highfive"];
/// Acts where the second buddy climbs on and rides along.
const RIDES: &[&str] = &["bike", "car", "swing", "plane", "boat"];
pub const EVENTS: &[&str] = &[
    "working", "permission", "done", "commit", "pass", "fail", "battery_low", "cpu_high", "idle",
    "back", "code_app", "design_app", "chat_app", "study_app", "game_app", "music_app", "water",
    "break", "focus", "rest", "hungry", "morning", "night", "plugged", "unplugged",
];
pub const ROLES: &[&str] =
    &["developer", "designer", "manager", "student", "writer", "gamer", "other"];
pub const SKINS: &[&str] = &[
    "panda", "calico", "bunny", "shiba", "redpanda", "fox", "bear", "koala", "dragon", "pandakid",
    "spiderkid",
    "bunnykid", "cat", "boy", "girl", "neutral", "dino",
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
        "spiderkid" => story("Web shot! Gotcha!", ("webbed", "So sticky!"), No, ("dance", "Web star!"), ("sad", "Unwrap me!")),
        "dino" => story("STOMP!", ("fly", "Earthquake!"), No, ("cheer", "Big feet!"), ("dizzy", "Still shaking")),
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

/// Everything a gift can hold: (picture, name, rarity). 0 is common, 2 is the rarest.
pub const ITEMS: &[(&str, &str, u8)] = &[
    ("🎩", "Top hat", 0),
    ("🧢", "Cap", 0),
    ("🎀", "Bow", 0),
    ("🌸", "Blossom", 0),
    ("🌻", "Sunflower", 0),
    ("🍀", "Clover", 0),
    ("🍄", "Mushroom", 0),
    ("🍎", "Apple", 0),
    ("🍓", "Strawberry", 0),
    ("🍩", "Donut", 0),
    ("🍪", "Cookie", 0),
    ("🍕", "Pizza", 0),
    ("🧁", "Cupcake", 0),
    ("🎈", "Balloon", 0),
    ("⚽", "Football", 0),
    ("🧸", "Teddy", 0),
    ("📚", "Books", 0),
    ("☕", "Coffee", 0),
    ("🐥", "Chick", 0),
    ("🐸", "Frog", 0),
    ("🐢", "Turtle", 0),
    ("🍉", "Melon", 0),
    ("🌵", "Cactus", 0),
    ("🧦", "Sock", 0),
    ("🎓", "Scholar cap", 1),
    ("👒", "Sun hat", 1),
    ("🎧", "Headphones", 1),
    ("🛸", "Saucer", 1),
    ("🪐", "Planet", 1),
    ("🦋", "Butterfly", 1),
    ("🐙", "Octopus", 1),
    ("🍣", "Sushi", 1),
    ("🎸", "Guitar", 1),
    ("🏆", "Trophy", 1),
    ("🌈", "Rainbow", 1),
    ("🔮", "Crystal ball", 1),
    ("👑", "Royal crown", 2),
    ("🦄", "Unicorn", 2),
    ("💎", "Diamond", 2),
    ("🐉", "Lucky dragon", 2),
];
const GIFTS_A_DAY: u32 = 2;

// Diwali follows the lunar calendar, so each year's date has to be listed. Add years as they near.
// The 2030 date differs by a day between calendars.
const DIWALI: &[(i32, u32, u32)] = &[(2027, 10, 29), (2028, 10, 17), (2029, 11, 5), (2030, 10, 26)];

/// (mark, what is said, what is worn) if this date is worth celebrating.
fn festival(today: (i32, u32, u32), birthday: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let (_, month, date) = today;
    Some(if birthday == format!("{month:02}-{date:02}") {
        ("birthday", "Happy birthday!", "🎂")
    } else if DIWALI.contains(&today) {
        ("fireworks", "Happy Diwali!", "🪔")
    } else if (month, date) == (1, 1) {
        ("fireworks", "Happy New Year!", "🥳")
    } else if month == 12 {
        ("snow", "It's snowing!", "🎄")
    } else {
        return None;
    })
}

const GROWN_DAYS: u32 = 3;
const LEGEND_DAYS: u32 = 14;

const LINES: [[usize; 3]; 8] =
    [[0, 1, 2], [3, 4, 5], [6, 7, 8], [0, 3, 6], [1, 4, 7], [2, 5, 8], [0, 4, 8], [2, 4, 6]];

/// Tic-tac-toe result: 0 not over, 1 the user, 2 the buddy, 3 a draw.
fn winner(board: &[u8; 9]) -> u8 {
    for [a, b, c] in LINES {
        if board[a] != 0 && board[a] == board[b] && board[b] == board[c] {
            return board[a];
        }
    }
    if board.contains(&0) { 0 } else { 3 }
}

/// The empty cell that would give this player a line.
fn finishing_cell(board: &[u8; 9], player: u8) -> Option<usize> {
    (0..9).find(|&cell| {
        let mut tried = *board;
        tried[cell] = player;
        board[cell] == 0 && winner(&tried) == player
    })
}

const PARTY_TICKS: u32 = secs(16);

/// One buddy plays the music and the other dances, then they swap.
struct Party {
    /// Still walking into place; the lights come on when they get there.
    arriving: bool,
    dj: usize,
    ticks_left: u32,
}

const HEARTS: u8 = 5;
const ROUND_TICKS: u32 = secs(2);

/// The two buddies take turns hitting until one has no hearts left.
struct Battle {
    hearts: [u8; 2],
    /// The user clicked this buddy, so its next hit is its signature move.
    cheered: [bool; 2],
    attacker: usize,
    arriving: bool,
    /// The winner is showing off; the hug comes next.
    won: bool,
    ticks_left: u32,
}

fn hearts(left: u8) -> String {
    "♥".repeat(left.into()) + &"♡".repeat((HEARTS - left).into())
}

/// What a character loves to eat and to do.
#[derive(Clone, Copy)]
struct Favourite {
    food: &'static str,
    /// The act that shows it eating.
    eating: &'static str,
    yum: &'static str,
    craving: &'static str,
    /// (act, what is said)
    hobby: (&'static str, &'static str),
}

fn favourite(skin: &str) -> Favourite {
    let f = |food, yum, craving, hobby| Favourite { food, eating: "eat", yum, craving, hobby };
    match skin {
        // The panda has a drawn bamboo stalk to chew.
        "panda" => Favourite { eating: "bamboo", ..f("🎋", "Bamboo! I love bamboo!", "I want bamboo...", ("roll", "Roly poly time")) },
        "boy" => f("🍔", "Burger! Yes!", "Burger, please...", ("skate", "Watch this trick")),
        "girl" => f("🍓", "Strawberries!", "Any strawberries?", ("sing", "")),
        "neutral" => f("🍕", "Pizza time!", "Pizza... please", ("guitar", "A new song")),
        "cat" => f("🐟", "Fishy! Purr", "Meow... fish?", ("nap", "Cat nap")),
        "calico" => f("🍣", "Sushi, lucky me", "Sushi would be lucky", ("wave", "Come, good luck!")),
        "bunny" => f("🥕", "Crunchy carrot!", "I smell no carrots", ("stunt", "Hop hop flip!")),
        "shiba" => f("🦴", "A bone! Woof!", "Bone? Bone!", ("football", "Ball! Ball!")),
        "redpanda" => f("🍎", "Sweet apple!", "An apple, maybe?", ("yoga", "Stretch tall")),
        "fox" => f("🍇", "Juicy grapes", "Grapes, anyone?", ("kite", "Catch the wind")),
        "bear" => f("🍯", "Honey! All mine", "Honey... honey...", ("fish", "Gone fishing")),
        "koala" => f("🌿", "Fresh leaves, yum", "Leaves, please", ("sit", "Just chilling")),
        "pandakid" => f("🍡", "Dango! Yay!", "Snack time?", ("car", "Beep beep")),
        "spiderkid" => f("🫐", "Berry good!", "Any berries?", ("fish", "Fishing with my web")),
        "bunnykid" => f("🍦", "Ice cream!", "Ice cream? Please?", ("bubbles", "Look, bubbles!")),
        "dragon" => f("🌶️", "Spicy! Hot hot!", "Something spicy...", ("balloon", "Up I go")),
        "dino" => f("🍖", "Big meaty bite!", "Dino is hungry!", ("dance", "Dino dance")),
        _ => f("🍙", "Yum!", "I'm hungry", ("dance", "")),
    }
}

/// The food the page draws for this character.
pub fn snack(skin: &str) -> &'static str {
    favourite(skin).food
}

/// How a character flies when thrown, and the mess it leaves on the screen.
#[derive(Clone, Copy)]
struct Style {
    /// Share of its speed kept on each bounce.
    bounce: f64,
    weight: f64,
    /// (act, what is said) in the air and once at rest.
    flying: (&'static str, &'static str),
    landed: (&'static str, &'static str),
    /// The kind of mark fx.html draws.
    mark: &'static str,
    boast: &'static str,
}

fn style(skin: &str) -> Style {
    let s = |bounce, weight, flying, landed, mark, boast| Style { bounce, weight, flying, landed, mark, boast };
    match skin {
        "dragon" => s(0.4, 0.35, ("fly", "Too easy, I fly!"), ("cheer", "Again!"), "scorch", "Hot delivery!"),
        "panda" => s(0.7, 1.0, ("roll", "Roly poly!"), ("dizzy", "Everything spins"), "bamboo", "Bamboo forest!"),
        "cat" => s(0.0, 1.0, ("stunt", "Meow!"), ("sit", "Cats land on feet"), "paws", "Paws everywhere!"),
        "calico" => s(0.4, 1.0, ("stunt", "Lucky toss!"), ("cheer", "Nailed it!"), "coins", "Coin rain!"),
        "bunny" => s(0.75, 0.8, ("jump", "Boing!"), ("dance", "Boing boing!"), "carrots", "Carrot storm!"),
        "shiba" => s(0.6, 1.0, ("run", "Zoomies!"), ("sit", "Fetched myself"), "mud", "Muddy paws!"),
        "redpanda" => s(0.55, 0.9, ("scared", "Eeep!"), ("love", "Catch me gently"), "leaves", "Leaf storm!"),
        "fox" => s(0.6, 0.5, ("fly", "Fox float~"), ("dance", "Ta-dah!"), "wisps", "Fox fire!"),
        "bear" => s(0.15, 1.8, ("falling", "Uh oh, heavy!"), ("sit", "THUD."), "honey", "Honey splash!"),
        // A koala grabs the wall instead of bouncing off it.
        "koala" => s(0.0, 0.8, ("scared", "Hold me..."), ("nap", "Zzz"), "eucalyptus", "Nap time, screen"),
        "boy" => s(0.5, 1.0, ("fly", "Super jump!"), ("dizzy", "Ow, my back"), "spears", "Spear shower!"),
        "girl" => s(0.55, 0.7, ("fly", "Wheee!"), ("dance", "Ten out of ten"), "sparkle", "Glitter bomb!"),
        "neutral" => s(0.45, 1.0, ("stunt", "Action shot!"), ("wave", "Did you get that?"), "photos", "Say cheese!"),
        "pandakid" => s(0.72, 0.9, ("roll", "Again again!"), ("cheer", "One more!"), "candy", "Candy rain!"),
        "spiderkid" => s(0.0, 0.7, ("stunt", "Web save!"), ("wave", "Stuck the landing"), "webs", "Webs everywhere!"),
        "dino" => s(0.25, 1.6, ("run", "Rawr-wee!"), ("cheer", "STOMP!"), "tracks", "Dino stomp!"),
        "bunnykid" => s(0.68, 0.6, ("balloon", "I'm a bubble!"), ("splat", "Pop!"), "gum", "Gum bubble!"),
        _ => s(0.5, 1.0, ("stunt", "Whoa!"), ("dizzy", "Phew"), "confetti", "Surprise!"),
    }
}

/// The shape the screen breaks into when this character hits it, as fx.html names it.
fn crack_of(skin: &str) -> &'static str {
    match skin {
        "dragon" => "crack_dragon",
        "panda" => "crack_panda",
        "cat" => "crack_cat",
        "calico" => "crack_calico",
        "bunny" => "crack_bunny",
        "shiba" => "crack_shiba",
        "redpanda" => "crack_redpanda",
        "fox" => "crack_fox",
        "bear" => "crack_bear",
        "koala" => "crack_koala",
        "boy" => "crack_boy",
        "girl" => "crack_girl",
        "neutral" => "crack_neutral",
        "pandakid" => "crack_pandakid",
        "spiderkid" => "crack_spiderkid",
        "bunnykid" => "crack_bunnykid",
        "dino" => "crack_dino",
        _ => "crack_custom",
    }
}

/// Things a character wonders about. Short enough for a two line bubble.
fn thoughts(skin: &str) -> [&'static str; 4] {
    match skin {
        "panda" => ["Is bamboo a salad?", "Black with white? Or...", "I could nap. Again.", "Who ate my bamboo? Me."],
        "cat" => ["Did I push that already?", "Your keyboard looks warm", "Why do boxes call me?", "I meant to fall."],
        "calico" => ["Am I lucky or just cute?", "Three colours, no plan", "Coins are very round.", "Wave at the bugs away?"],
        "bunny" => ["Are carrots orange sticks?", "My ears heard something", "Hop now or hop later?", "Do clouds taste soft?"],
        "shiba" => ["Who is a good dog? Me?", "That ball looked at me", "Walk? Did you say walk?", "I buried it... where?"],
        "redpanda" => ["Am I a panda or a fox?", "Google me. I was first.", "Apples fear me.", "This tail needs a pillow"],
        "fox" => ["I know a secret...", "Is that window watching?", "Clever plan. Forgot it.", "What did I say? Nothing."],
        "bear" => ["Honey or nap? Both.", "Winter is a long weekend", "Am I big or are you far?", "Bears do not do Mondays"],
        "koala" => ["...what was I thinking?", "Five more hours please", "Leaves again? Lovely.", "Hugging is my job."],
        "boy" => ["Could I jump that window?", "One more level...", "Homework can wait.", "Am I the main character?"],
        "girl" => ["New song idea!", "Which way is Friday?", "Glitter fixes things.", "I deserve a strawberry"],
        "neutral" => ["Great light for a photo", "Pizza is a circle pie", "Did I save that file?", "Rename: final_v2_real"],
        "spiderkid" => ["Is my web strong enough?", "Eight legs would be handy", "I left webs up there", "Do flies taste of berry?"],
        "pandakid" => ["Do pandas wear kid suits?", "Snack o'clock yet?", "I am half panda today", "Why is bedtime so early?"],
        "bunnykid" => ["Can bubbles be pets?", "My hood has ears. Wow.", "Ice cream for lunch?", "I can almost whistle"],
        "dragon" => ["Where is my treasure?", "Toast, anyone? I can.", "Flying beats stairs.", "Was I ever this small?"],
        "dino" => ["Meteor? What meteor?", "Tiny arms, big dreams", "Stomp softly. Or not.", "Am I extinct? Rude."],
        _ => ["Hmm...", "What if...", "I wonder...", "Never mind."],
    }
}

/// The liquid a character sails on, as fx.html names it.
fn sea_of(skin: &str) -> &'static str {
    match skin {
        "dragon" => "sea_dragon",
        "panda" => "sea_panda",
        "cat" => "sea_cat",
        "calico" => "sea_calico",
        "bunny" => "sea_bunny",
        "shiba" => "sea_shiba",
        "redpanda" => "sea_redpanda",
        "fox" => "sea_fox",
        "bear" => "sea_bear",
        "koala" => "sea_koala",
        "boy" => "sea_boy",
        "girl" => "sea_girl",
        "neutral" => "sea_neutral",
        "pandakid" => "sea_pandakid",
        "spiderkid" => "sea_spiderkid",
        "bunnykid" => "sea_bunnykid",
        "dino" => "sea_dino",
        _ => "sea_custom",
    }
}

// Speeds are in points per tick.
/// Ways to get from one corner to another. Crawling follows the edge of the screen.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Path {
    Crawl,
    Rope,
    Jump,
    Float,
    Fly,
    Swing,
    Dangle,
}

/// Where a body is, part way through a swing on a web tied to the top of the screen. It eases
/// like a pendulum, and the web is pulled in as needed to lift it over the floor mid-swing.
fn swing_point(area: Rect, size: f64, from: (f64, f64), to: (f64, f64), share: f64) -> (f64, f64) {
    let (half, hand) = (size / 2.0, size * 0.06);
    let anchor = ((from.0 + to.0) / 2.0 + half, area.top);
    let polar = |body: (f64, f64)| {
        let (x, y) = (body.0 + half - anchor.0, body.1 + hand - anchor.1);
        (x.hypot(y), y.atan2(x))
    };
    let ((near, start), (far, end)) = (polar(from), polar(to));
    let eased = (1.0 - (share * std::f64::consts::PI).cos()) / 2.0;
    let angle = start + (end - start) * eased;
    let lowest = area.top + area.height - size + hand - size * 1.5 * (share * std::f64::consts::PI).sin();
    let mut length = near + (far - near) * eased;
    if angle.sin() > 0.01 {
        length = length.min((lowest - anchor.1) / angle.sin());
    }
    (
        (anchor.0 + length * angle.cos() - half).clamp(area.left, (area.left + area.width - size).max(area.left)),
        (anchor.1 + length * angle.sin() - hand).clamp(area.top, (area.top + area.height - size).max(area.top)),
    )
}

struct Leg {
    path: Path,
    from: (f64, f64),
    to: (f64, f64),
    done: u32,
    ticks: u32,
}

/// A round of one screen: every corner, in a random order.
struct Tour {
    area: Rect,
    stops: Vec<(f64, f64)>,
    leg: Option<Leg>,
    dangled: bool,
}

/// A line strung across the screen for fx.html to draw, in screen points.
pub struct Rope {
    pub kind: &'static str,
    pub from: (f64, f64),
    pub to: (f64, f64),
    /// Let out and pulled back in, for hanging from the ceiling.
    pub reel: bool,
    /// Where a swinging web's end goes, in even steps of time. `from` is where it is tied.
    pub swing: Vec<(f64, f64)>,
    pub ms: u64,
}

/// The way each character likes best to cross the screen, and what it says doing it.
fn shortcut(skin: &str) -> (Path, &'static str) {
    match skin {
        "dragon" => (Path::Fly, "Wings beat walking"),
        "boy" => (Path::Rope, "Zipline!"),
        "girl" => (Path::Float, "Up, up and away!"),
        "neutral" => (Path::Rope, "Cable cam, rolling!"),
        "cat" => (Path::Jump, "Pounce!"),
        "panda" => (Path::Rope, "Bamboo express!"),
        "calico" => (Path::Rope, "Lucky line!"),
        "bunny" => (Path::Jump, "Super hop!"),
        "shiba" => (Path::Jump, "Such zoom!"),
        "redpanda" => (Path::Jump, "Tail first!"),
        "fox" => (Path::Float, "Fox drift~"),
        "bear" => (Path::Rope, "Honey line!"),
        "koala" => (Path::Rope, "Slow vine..."),
        "pandakid" => (Path::Jump, "Cannonball!"),
        "spiderkid" => (Path::Swing, "Web swing!"),
        "bunnykid" => (Path::Float, "Bubble ride!"),
        "dino" => (Path::Jump, "RAWR-leap!"),
        _ => (Path::Rope, "Hang on!"),
    }
}

/// The body sits at the top of its window rather than the bottom: near the top of the screen,
/// and when hanging from the ceiling, where ears and tails need the room underneath.
pub fn sits_high(pet: &Pet, size: f64, top: f64) -> bool {
    pet.side == "top" || pet.y < top + size * 0.5
}

/// Top left of a buddy's window, which is 1.5 buddies square. The body sits against whichever
/// side of it the buddy stands on, so the window never has to leave the top or sides of the screen.
pub fn window_corner(pet: &Pet, size: f64, top: f64) -> (f64, f64) {
    let across = match pet.side {
        "right" => 0.5,
        "left" => 0.0,
        _ => 0.25,
    };
    let down = if sits_high(pet, size, top) { 0.0 } else { 0.5 };
    (pet.x - size * across, pet.y - size * down)
}

const THROW_MIN: f64 = 14.0;
const THROW_MAX: f64 = 60.0;
const CRACK_SPEED: f64 = 20.0;
const CLING_TICKS: u32 = secs(3);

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
    /// "MM-DD", or empty.
    pub birthday: String,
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
            birthday: String::new(),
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
    /// Times today the buddies were hidden right after starting something on their own.
    pub hides_today: u32,
    pub gifts_today: u32,
    /// A gift has landed and not been opened yet.
    pub gift_waiting: bool,
    /// How many of each item has been found.
    pub album: BTreeMap<String, u32>,
    /// The found item being worn on the head, or empty.
    pub topper: String,
    /// Days the buddies have been used, which is how they grow up.
    pub days: u32,
    /// Day of the last festival celebration.
    pub festival_day: i64,
}

impl Store {
    pub fn upgrade(&mut self) {
        if self.settings.version < SETTINGS_VERSION {
            let defaults = Settings::default();
            self.settings.size = defaults.size;
            self.settings.big_drop = defaults.big_drop;
            self.settings.version = SETTINGS_VERSION;
        }
        // Buddies that have been around since before they could grow do not turn back into babies.
        if self.days == 0 && self.xp >= 100 {
            self.days = GROWN_DAYS;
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

#[derive(Clone, Copy, Debug, PartialEq)]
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

/// The screen a point is on, or the closest one if it is on none.
pub fn nearest(screens: &[Rect], x: f64, y: f64) -> Option<usize> {
    let away = |screen: &Rect| {
        let across = (screen.left - x).max(x - screen.left - screen.width).max(0.0);
        let down = (screen.top - y).max(y - screen.top - screen.height).max(0.0);
        across.hypot(down)
    };
    (0..screens.len()).min_by(|a, b| away(&screens[*a]).total_cmp(&away(&screens[*b])))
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
    /// The usable part of every monitor. The bounds above are the main one's.
    pub screens: Vec<Rect>,
}

impl World {
    /// The world as seen from a point: the bounds of the screen it is on and the windows there.
    /// A side that touches another screen is open by one buddy's width, so it can walk through.
    fn around(&self, x: f64, y: f64, size: f64) -> World {
        let screen = nearest(&self.screens, x, y).map_or(
            Rect { left: self.left, top: self.top, width: self.right - self.left, height: self.floor - self.top },
            |index| self.screens[index],
        );
        let (right, floor) = (screen.left + screen.width, screen.top + screen.height);
        // A side dock leaves a small gap between the usable areas of two screens.
        let touches = |edge: f64, other_side: fn(&Rect) -> f64| {
            self.screens.iter().any(|other| {
                (other_side(other) - edge).abs() <= 100.0
                    && other.top < floor
                    && other.top + other.height > screen.top
            })
        };
        let open_left = touches(screen.left, |other| other.left + other.width);
        let open_right = touches(right, |other| other.left);
        let here = |window: &&Rect| {
            self.screens.len() < 2 || (window.left < right && window.left + window.width > screen.left)
        };
        World {
            left: if open_left { screen.left - size } else { screen.left },
            right: if open_right { right + size } else { right },
            top: screen.top,
            floor,
            windows: self.windows.iter().filter(here).copied().collect(),
            cursor_x: self.cursor_x,
            screens: self.screens.clone(),
        }
    }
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
    /// Thrown by the user and not at rest yet.
    pub flung: bool,
    speed_x: f64,
    cling: u32,
    cracked: bool,
    tour: Option<Tour>,
    /// The screen edge it stands on: "" for the ground, else "right", "left" or "top".
    pub side: &'static str,
    /// Spinning through the air.
    pub leaping: bool,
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
            flung: false,
            speed_x: 0.0,
            cling: 0,
            cracked: false,
            tour: None,
            side: "",
            leaping: false,
        }
    }

    fn start(&mut self, act: &'static str, ticks: u32, say: &str) {
        (self.tour, self.side, self.leaping) = (None, "", false);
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
        "plane" => Some(cruise),
        // Someone lifted off the ground by a friend's move.
        "fly" => Some(1.0),
        "blaze" => Some(0.35),
        "special" if flies => Some(0.3),
        "walk" | "run" | "chase" if flies => Some(cruise),
        _ => None,
    }
}

/// One tick of a thrown buddy. Returns where to crack the screen, once per throw.
fn fly(pet: &mut Pet, size: f64, world: &World, style: Style) -> Option<(f64, f64)> {
    count_down(pet);
    if pet.cling > 0 {
        pet.cling -= 1;
        return None;
    }
    let ledge = (pet.fall_speed >= 0.0).then(|| ledge_under(pet, size, world)).flatten();
    let floor = ledge.map_or(world.floor, |window| window.top) - size;
    let right = (world.right - size).max(world.left);
    // The highest the OS lets the window go, the same limit as dragging.
    let ceiling = world.top + size * 0.5;
    pet.fall_speed += GRAVITY * style.weight;
    pet.x += pet.speed_x;
    pet.y += pet.fall_speed;
    pet.speed_x *= 0.99;
    let mut impact = 0.0_f64;

    if pet.x < world.left || pet.x > right {
        pet.x = pet.x.clamp(world.left, right);
        impact = pet.speed_x.abs();
        if style.mark == "eucalyptus" || style.mark == "webs" {
            (pet.speed_x, pet.fall_speed, pet.cling) = (0.0, 0.0, CLING_TICKS);
            pet.start("sit", secs(30), if style.mark == "webs" { "Stuck it!" } else { "Hugging the wall" });
        } else {
            pet.speed_x = -pet.speed_x * style.bounce.max(0.3);
        }
    }
    if pet.y < ceiling {
        pet.y = ceiling;
        impact = impact.max(pet.fall_speed.abs());
        pet.fall_speed = -pet.fall_speed * style.bounce;
    }
    let mut landed = false;
    if pet.y >= floor && pet.cling == 0 {
        pet.y = floor;
        impact = impact.max(pet.fall_speed);
        if pet.fall_speed * style.bounce > THROW_MIN {
            pet.fall_speed = -pet.fall_speed * style.bounce;
            pet.speed_x *= 0.8;
        } else {
            landed = true;
        }
    }
    if pet.speed_x.abs() > 0.5 {
        pet.direction = pet.speed_x.signum();
    }
    if landed {
        (pet.flung, pet.fall_speed, pet.speed_x) = (false, 0.0, 0.0);
        // A permission prompt that arrived mid-air must stay up.
        if pet.act != "alert" {
            pet.start(style.landed.0, secs(4), style.landed.1);
        }
    }
    // A bear is heavy enough to crack the screen with far less speed.
    let needed = if style.weight > 1.5 { CRACK_SPEED / 2.0 } else { CRACK_SPEED };
    let cracks = impact >= needed && !pet.cracked;
    pet.cracked |= cracks;
    cracks.then_some((pet.x + size / 2.0, pet.y + size / 2.0))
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

    // Feet below the floor means it walked on to a screen whose floor is higher: hop up to it.
    if lift.is_none() && pet.fall_speed == 0.0 && pet.y > floor - size + 1.0 {
        pet.fall_speed = -(2.0 * (pet.y + size - floor + 30.0).sqrt() + 1.0);
    }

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
        "plane" => 7.0,
        "boat" => 2.5,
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
    } else if pet.flung {
        pet.act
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
    battle: Option<Battle>,
    party: Option<Party>,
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
    /// (kind, x, y) of marks to draw on the screen.
    pub marks: Vec<(&'static str, f64, f64)>,
    pub ropes: Vec<Rope>,
    /// Ticks since the buddies last started something on their own.
    since_show: u32,
    next_gift: u32,
    /// (year, month, date)
    today: (i32, u32, u32),
    /// Focus mode: sit in a corner until switched off.
    pub calm: bool,
    /// The show now running was their own idea.
    unasked: bool,
    /// The sea is drawn across the screen.
    afloat: bool,
    /// Monitors as of the last tick.
    screens: Vec<Rect>,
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
            battle: None,
            party: None,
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
            marks: Vec::new(),
            ropes: Vec::new(),
            since_show: u32::MAX,
            next_gift: secs(5 * 60),
            today: (0, 0, 0),
            screens: Vec::new(),
            calm: false,
            unasked: false,
            afloat: false,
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
        [("web", 1), ("hat", 2), ("glasses", 3), ("cape", 4), ("crown", 6)]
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
        // Getting off a plane means floating down, not falling.
        (second.gliding, second.airborne) = (true, false);
        second.say_ticks = secs(2);
        second.x = x - direction * size * 0.7;
        second.y = y;
    }

    fn screen_of(&self, index: usize) -> usize {
        let half = self.store.settings.size / 2.0;
        nearest(&self.screens, self.pets[index].x + half, self.pets[index].y + half).unwrap_or(0)
    }

    fn same_screen(&self) -> bool {
        self.pet_count() < 2 || self.screen_of(0) == self.screen_of(1)
    }

    /// Before a show for two, the other buddy comes over to the host's monitor.
    fn gather(&mut self, host: usize) {
        if self.same_screen() {
            return;
        }
        let Some(screen) = self.screens.get(self.screen_of(host)).copied() else {
            return;
        };
        let size = self.store.settings.size;
        let beside = self.pets[host].x + size * 1.2;
        let right = (screen.left + screen.width - size).max(screen.left);
        let x = if beside > right { self.pets[host].x - size * 1.2 } else { beside };
        let guest = &mut self.pets[1 - host];
        guest.x = x.clamp(screen.left, right);
        guest.y = screen.top + screen.height - size;
        (guest.airborne, guest.gliding, guest.fall_speed) = (false, false, 0.0);
    }

    /// Takes the board after the user's move, adds the buddy's and says who won.
    /// The usable part of the screen a buddy is on.
    fn area_of(&self, index: usize, world: &World) -> Rect {
        self.screens.get(self.screen_of(index)).copied().unwrap_or(Rect {
            left: world.left,
            top: world.top,
            width: world.right - world.left,
            height: world.floor - world.top,
        })
    }

    fn start_tour(&mut self, index: usize, world: &World) {
        let size = self.store.settings.size;
        let area = self.area_of(index, world);
        let (left, top) = (area.left, area.top);
        let (right, floor) = ((left + area.width - size).max(left), (top + area.height - size).max(top));
        let mut stops = vec![(left, floor), (right, floor), (right, top), (left, top)];
        for last in (1..stops.len()).rev() {
            let other = self.roll(last + 1);
            stops.swap(last, other);
        }
        let pet = &mut self.pets[index];
        if pet.held || pet.flung {
            return;
        }
        pet.start("walk", 0, "");
        (pet.x, pet.y) = (pet.x.clamp(left, right), pet.y.clamp(top, floor));
        (pet.airborne, pet.fall_speed, pet.dropped_from) = (false, 0.0, None);
        pet.tour = Some(Tour { area, stops, leg: None, dangled: false });
        self.next_leg(index);
    }

    /// Picks how to reach the next corner, or comes down once every corner has been seen.
    fn next_leg(&mut self, index: usize) {
        let Some(mut tour) = self.pets[index].tour.take() else {
            return;
        };
        let size = self.store.settings.size;
        let skin = self.store.settings.skins[index].clone();
        let from = (self.pets[index].x, self.pets[index].y);
        let area = tour.area;
        let (left, top) = (area.left, area.top);
        let (right, floor) = ((left + area.width - size).max(left), (top + area.height - size).max(top));
        let near = |a: f64, b: f64| (a - b).abs() < 2.0;
        // fx.html has one window, on one screen at a time, so a second buddy on another monitor
        // goes without lines instead of dragging the first one's across.
        let owner = usize::from(self.pet_count() == 2 && self.store.settings.skins[1] == "spiderkid");
        // With screen effects off nothing draws a line, so nothing may hang from one.
        let roped = self.store.settings.refresh_effect && (index == owner || self.same_screen());

        let corner = (near(from.0, left) || near(from.0, right)) && near(from.1, top);
        let (favourite, cry) = shortcut(&skin);
        let webs = favourite == Path::Swing;
        // Someone with webs always hangs from the ceiling once.
        let dangle = corner && roped && !tour.dangled && skin != "dragon" && (webs || self.roll(3) == 0);
        let to = if dangle {
            tour.dangled = true;
            Some((from.0, top + (floor - top) * 0.55))
        } else {
            std::iter::from_fn(|| tour.stops.pop()).find(|stop| !(near(stop.0, from.0) && near(stop.1, from.1)))
        };
        let Some(to) = to else {
            let pet = &mut self.pets[index];
            if pet.y < floor - 2.0 {
                pet.start("umbrella", secs(3), "Coming down!");
                pet.gliding = true;
            } else {
                pet.start("cheer", secs(3), "Ta-da!");
            }
            return;
        };

        let edge = if near(from.1, floor) && near(to.1, floor) {
            Some("")
        } else if near(from.0, right) && near(to.0, right) {
            Some("right")
        } else if near(from.1, top) && near(to.1, top) {
            Some("top")
        } else if near(from.0, left) && near(to.0, left) {
            Some("left")
        } else {
            None
        };
        let crawls = match edge {
            // With webs it only crawls up and down the walls, and swings across.
            Some(side) if webs => side == "right" || side == "left",
            Some(_) => self.roll(4) != 0,
            None => false,
        };
        let path = if dangle {
            Path::Dangle
        } else if skin == "dragon" {
            // A dragon never walks.
            Path::Fly
        } else if crawls {
            Path::Crawl
        } else if webs || self.roll(3) != 0 {
            favourite
        } else {
            [Path::Rope, Path::Jump, Path::Float][self.roll(3)]
        };
        let path = if matches!(path, Path::Rope | Path::Swing) && !roped { Path::Jump } else { path };
        let flying = style(&skin).flying;
        // Act, what is said, and points covered in a tick.
        let (act, say, pace) = match path {
            Path::Crawl if self.roll(3) == 0 => ("run", "", 11.0),
            Path::Crawl => ("walk", "", 7.0),
            Path::Rope => ("zip", "Wheee!", 13.0),
            Path::Jump => (flying.0, flying.1, 16.0),
            Path::Float => ("balloon", "Floating...", 7.0),
            Path::Fly => ("fly", "Catch me!", 14.0),
            Path::Swing => ("zip", "Web swing!", 14.0),
            Path::Dangle => ("wave", "Look, upside down!", 0.0),
        };
        let distance = (to.0 - from.0).hypot(to.1 - from.1);
        let ticks = if path == Path::Dangle {
            secs(3)
        } else {
            ((distance / (pace * self.store.settings.speed.max(0.1))) as u32).max(secs(1))
        };

        let pet = &mut self.pets[index];
        (pet.act, pet.act_ticks) = (act, u32::MAX);
        pet.side = match path {
            Path::Crawl => edge.unwrap_or(""),
            Path::Dangle => "top",
            _ => "",
        };
        pet.leaping = path == Path::Jump;
        if path != Path::Dangle {
            // Which way it faces, seen from the buddy once it is turned on to that edge.
            let forwards = match pet.side {
                "right" => to.1 < from.1,
                "left" => to.1 > from.1,
                "top" => to.0 < from.0,
                _ => to.0 > from.0,
            };
            pet.direction = if forwards { 1.0 } else { -1.0 };
        }
        let say = if path == favourite && path != Path::Crawl { cry } else { say };
        if !say.is_empty() {
            pet.talk(say);
        }
        // Grabbing a buddy leaves its rope up until this runs out, which looks like a rope left behind.
        let ms = u64::from(ticks) * TICK_MS;
        let hand = (size / 2.0, size * 0.06);
        match path {
            Path::Rope => self.ropes.push(Rope {
                kind: sea_of(&skin),
                from: (from.0 + hand.0, from.1 + hand.1),
                to: (to.0 + hand.0, to.1 + hand.1),
                reel: false,
                swing: Vec::new(),
                ms: ms + 300,
            }),
            Path::Swing => self.ropes.push(Rope {
                kind: sea_of(&skin),
                from: ((from.0 + to.0) / 2.0 + hand.0, top),
                to: (to.0 + hand.0, to.1 + hand.1),
                reel: false,
                swing: (0..=12)
                    .map(|step| swing_point(area, size, from, to, f64::from(step) / 12.0))
                    .map(|body| (body.0 + hand.0, body.1 + hand.1))
                    .collect(),
                ms,
            }),
            Path::Dangle => self.ropes.push(Rope {
                kind: sea_of(&skin),
                from: (from.0 + hand.0, top),
                to: (to.0 + hand.0, to.1 + hand.1),
                reel: true,
                swing: Vec::new(),
                ms,
            }),
            _ => {}
        }
        tour.leg = Some(Leg { path, from, to, done: 0, ticks });
        self.pets[index].tour = Some(tour);
    }

    fn run_tour(&mut self, index: usize) {
        let size = self.store.settings.size;
        let pet = &mut self.pets[index];
        if pet.held || pet.flung {
            pet.tour = None;
            return;
        }
        count_down(pet);
        let Some(tour) = &mut pet.tour else {
            return;
        };
        let area = tour.area;
        let Some(leg) = &mut tour.leg else {
            return;
        };
        leg.done += 1;
        let share = (f64::from(leg.done) / f64::from(leg.ticks)).min(1.0);
        let hump = (share * std::f64::consts::PI).sin();
        let along = |from: f64, to: f64| from + (to - from) * share;
        let (x, y) = match leg.path {
            // Down on the thread and back up again.
            Path::Dangle => (leg.from.0, leg.from.1 + (leg.to.1 - leg.from.1) * hump),
            Path::Jump => {
                // The jump bulges towards the middle of the screen.
                let middle = (area.left + (area.width - size) / 2.0, area.top + (area.height - size) / 2.0);
                let bulge = hump * 0.35;
                (
                    along(leg.from.0, leg.to.0) + (middle.0 - (leg.from.0 + leg.to.0) / 2.0) * bulge,
                    along(leg.from.1, leg.to.1) + (middle.1 - (leg.from.1 + leg.to.1) / 2.0) * bulge,
                )
            }
            Path::Swing => swing_point(area, size, leg.from, leg.to, share),
            _ => (along(leg.from.0, leg.to.0), along(leg.from.1, leg.to.1)),
        };
        let arrived = leg.done >= leg.ticks + secs(1) / 3;
        (pet.x, pet.y) = (x, y);
        if arrived {
            self.next_leg(index);
        }
    }

    pub fn tic_tac_toe(&mut self, board: &mut [u8; 9]) -> u8 {
        let mut result = winner(board);
        if result == 0 {
            // It misses a block now and then, so it can be beaten.
            let block = finishing_cell(board, 1).filter(|_| self.roll(4) > 0);
            let cell = finishing_cell(board, 2).or(block).unwrap_or_else(|| {
                let free: Vec<usize> = (0..9).filter(|&cell| board[cell] == 0).collect();
                if board[4] == 0 { 4 } else { free[self.roll(free.len())] }
            });
            board[cell] = 2;
            result = winner(board);
        }
        match result {
            1 => {
                self.store.xp += 5;
                self.say_all("sad", secs(5), "You win! Again?");
            }
            2 => self.say_all("cheer", secs(5), "I win!"),
            3 => self.say_all("wave", secs(5), "A draw!"),
            _ => {}
        }
        result
    }

    fn say_all(&mut self, act: &'static str, ticks: u32, say: &str) {
        self.end_ride();
        self.stop_battle();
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
        if event == "hungry" && rule.is_none() {
            say = favourite(&self.store.settings.skins[0]).craving;
        }
        if matches!(event, "done" | "commit" | "pass") {
            self.store.xp += 5;
        }
        // Only a permission prompt and health reminders get through to a focusing buddy.
        if self.focusing() && !matches!(event, "permission" | "focus" | "water" | "break") {
            return;
        }
        match event {
            "plugged" => self.strike = Some(true),
            "unplugged" => self.strike = Some(false),
            _ => {}
        }
        // Coding events arrive all the time and would end every battle, so they are skipped.
        // Reminders and permission prompts still break it up.
        let chatty = matches!(event, "working" | "done" | "commit" | "pass" | "fail")
            || event.ends_with("_app");
        if (self.battle.is_some() || self.party.is_some()) && chatty {
            return;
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

    pub fn set_date(&mut self, year: i32, month: u32, date: u32) {
        self.today = (year, month, date);
    }

    pub fn stage(&self) -> &'static str {
        match self.store.days {
            0..GROWN_DAYS => "baby",
            GROWN_DAYS..LEGEND_DAYS => "grown",
            _ => "legend",
        }
    }

    /// What the buddies wear for today's festival.
    pub fn costume(&self) -> Option<&'static str> {
        festival(self.today, &self.store.settings.birthday).map(|(_, _, worn)| worn)
    }

    /// What is on their heads. Something the user chose wins over the festival costume.
    pub fn topper(&self) -> &str {
        match self.store.topper.as_str() {
            "" => self.costume().unwrap_or(""),
            chosen => chosen,
        }
    }

    /// A mark on whichever monitor the first buddy is on.
    fn mark_here(&mut self, kind: &'static str) {
        let half = self.store.settings.size / 2.0;
        self.marks.push((kind, self.pets[0].x + half, self.pets[0].y + half));
    }

    fn celebrate(&mut self, mark: &'static str, say: &str) {
        self.since_show = 0;
        self.say_all("cheer", secs(8), say);
        self.mark_here(mark);
    }

    /// Local date and time, for the daily missions and meeting reminders.
    pub fn set_clock(&mut self, day: i64, minute: i32) {
        let mut new_day = false;
        if day != self.store.day {
            new_day = true;
            self.store.days += 1;
            self.store.day = day;
            self.store.counts = Counts::default();
            self.store.claimed.clear();
            self.store.hides_today = 0;
            self.store.gifts_today = 0;
        }
        // A laptop can wake on a new day at the same minute it went to sleep.
        if minute == self.last_minute && !new_day {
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
        if new_day && !self.focusing() {
            let days = self.store.days;
            if days == GROWN_DAYS {
                self.celebrate("confetti", "I grew up!");
            } else if days == LEGEND_DAYS {
                self.celebrate("fireworks", "I'm a LEGEND now!");
            } else if days % 10 == 0 {
                self.celebrate("confetti", &format!("Day {days} together!"));
            }
        }
        if let Some((mark, say, _)) = festival(self.today, &self.store.settings.birthday) {
            // Waits for a quiet moment rather than cutting something off.
            if self.store.festival_day != day && self.may_interrupt() && self.free() {
                self.store.festival_day = day;
                self.celebrate(mark, say);
            }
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
        self.stop_battle();
        self.store.hunger = self.store.hunger.saturating_sub(40);
        self.store.xp += 10;
        self.store.counts.feeds += 1;
        self.eat();
        self.reward_missions();
    }

    /// Each buddy eats its own favourite and says so.
    fn eat(&mut self) {
        for index in 0..self.pet_count() {
            let loved = favourite(&self.store.settings.skins[index]);
            self.pets[index].start(loved.eating, secs(4), loved.yum);
        }
    }

    /// One buddy stops to wonder about something.
    fn ponder(&mut self) {
        self.end_ride();
        let index = self.roll(self.pet_count());
        // Now and then it is about you.
        let name = self.store.settings.user_name.clone();
        let line = if !name.is_empty() && self.roll(6) == 0 {
            format!("Does {name} ever blink?")
        } else if self.last_minute >= 0 && self.last_minute / 60 >= 23 && self.roll(3) == 0 {
            "Why are we still awake?".to_string()
        } else {
            thoughts(&self.store.settings.skins[index])[self.roll(4)].to_string()
        };
        self.pets[index].start("think", secs(6), &line);
        self.pets[index].say_ticks = secs(6);
    }

    fn hobby(&mut self) {
        for index in 0..self.pet_count() {
            let (act, say) = favourite(&self.store.settings.skins[index]).hobby;
            self.pets[index].start(act, secs(6), say);
        }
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

    fn drop_gift(&mut self) {
        self.store.gift_waiting = true;
        self.store.gifts_today += 1;
        self.since_show = 0;
        self.pets[0].start("wave", secs(6), "A gift! Click me!");
    }

    /// Counts down only while nothing else is going on.
    fn gift_timer(&mut self) {
        if self.store.gift_waiting
            || self.store.gifts_today >= GIFTS_A_DAY
            || !self.may_interrupt()
            || !self.free()
        {
            return;
        }
        if self.next_gift > 0 {
            self.next_gift -= 1;
            return;
        }
        self.next_gift = secs(20 * 60 + self.roll(70 * 60) as u32);
        self.drop_gift();
    }

    fn open_gift(&mut self) {
        let luck = self.roll(100);
        let rarity = if luck < 6 { 2 } else if luck < 30 { 1 } else { 0 };
        let pool: Vec<_> = ITEMS.iter().filter(|item| item.2 == rarity).collect();
        let (picture, name, _) = *pool[self.roll(pool.len())];
        let owned = self.store.album.entry(picture.to_string()).or_insert(0);
        *owned += 1;
        let say = if *owned == 1 {
            format!("New: {picture} {name}!")
        } else {
            format!("Another {picture}")
        };
        self.store.gift_waiting = false;
        self.store.xp += 10;
        self.pets[0].start("cheer", secs(6), &say);
    }

    /// Only something already found can be worn. An empty name takes it off.
    pub fn wear_item(&mut self, picture: &str) {
        if picture.is_empty() || self.store.album.contains_key(picture) {
            self.store.topper = picture.to_string();
        }
    }

    pub fn poke(&mut self, index: usize) {
        if let Some(battle) = &mut self.battle {
            battle.cheered[index] = true;
            // A round about to land would replace the bubble before it is ever drawn.
            battle.ticks_left = battle.ticks_left.max(secs(1));
            // A standing pose, or the clicked buddy strolls off until the next round.
            self.pets[index].start("love", secs(30), "Power up!");
            return;
        }
        self.end_ride();
        if index == 0 && self.store.gift_waiting {
            self.open_gift();
            return;
        }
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
            // A click is a pick up and a drop, and it stops a buddy that was still walking
            // over, so the next round has to check the distance again.
            if let Some(battle) = &mut self.battle {
                battle.arriving = false;
                battle.ticks_left = battle.ticks_left.min(ROUND_TICKS);
            }
        }
        let pet = &mut self.pets[index];
        pet.airborne = false;
        if !held && pet.held {
            pet.dropped_from = Some(pet.y);
        }
        pet.held = held;
        pet.fall_speed = 0.0;
        if held {
            self.stop_party();
        }
        let pet = &mut self.pets[index];
        if held {
            (pet.flung, pet.speed_x, pet.cling) = (false, 0.0, 0);
        }
    }

    /// The user let go while still moving. Slow releases stay an ordinary drop.
    pub fn fling(&mut self, index: usize, speed_x: f64, speed_y: f64) {
        if !speed_x.is_finite() || !speed_y.is_finite() || speed_x.hypot(speed_y) < THROW_MIN {
            return;
        }
        self.scene = None;
        let style = style(&self.store.settings.skins[index]);
        let pet = &mut self.pets[index];
        pet.start(style.flying.0, secs(30), style.flying.1);
        pet.speed_x = speed_x.clamp(-THROW_MAX, THROW_MAX);
        pet.fall_speed = speed_y.clamp(-THROW_MAX, THROW_MAX);
        (pet.flung, pet.cracked, pet.airborne) = (true, false, false);
        pet.dropped_from = None;
        self.store.xp += 1;
    }

    /// The buddy shows off and leaves its own kind of mark on the screen.
    fn mischief(&mut self, wanted: usize) {
        self.end_ride();
        self.scene = None;
        let actor = wanted.min(self.pet_count() - 1);
        if self.focusing() {
            self.pets[actor].talk("Not during focus!");
            return;
        }
        let style = style(&self.store.settings.skins[actor]);
        self.pets[actor].start("special", secs(4), style.boast);
        if self.pet_count() == 2 {
            self.pets[1 - actor].start("scared", secs(3), "Hey!");
        }
        let size = self.store.settings.size;
        let pet = &self.pets[actor];
        self.marks.push((style.mark, pet.x + size / 2.0, pet.y + size / 2.0));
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
            self.stop_battle();
        }
        self.store.settings = settings;
    }

    /// Both walk to the middle, then do the act facing each other.
    fn duet(&mut self, act: &'static str) {
        self.end_ride();
        self.gather(0);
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
        self.gather(actor);
        self.face_off(0.4);
        self.scene = Some(Scene { actor, stage: 0, ticks_left: secs(8), script });
    }

    /// Far enough apart that a flame or spear reaches the friend without covering it.
    fn face_off(&mut self, half_gap: f64) {
        let size = self.store.settings.size;
        let middle = (self.pets[0].x + self.pets[1].x) / 2.0;
        let first_is_left = self.pets[0].x <= self.pets[1].x;
        for (index, pet) in self.pets.iter_mut().enumerate() {
            let left_side = (index == 0) == first_is_left;
            pet.start("walk", 0, "");
            pet.target_x = Some(middle + if left_side { -size * half_gap } else { size * half_gap });
        }
    }

    fn start_battle(&mut self) {
        self.end_ride();
        self.scene = None;
        self.gather(0);
        self.face_off(0.4);
        self.pets[0].talk("Click to cheer me!");
        let attacker = self.roll(2);
        self.battle = Some(Battle {
            hearts: [HEARTS; 2],
            cheered: [false; 2],
            attacker,
            arriving: true,
            won: false,
            ticks_left: secs(8),
        });
    }

    fn start_party(&mut self) {
        self.end_ride();
        self.scene = None;
        if self.focusing() {
            self.pets[0].start("sit", secs(4), "Not during focus!");
            return;
        }
        self.gather(0);
        // Wide enough that the decks do not cover the dancer.
        if self.pet_count() == 2 {
            self.face_off(0.85);
        }
        self.pets[0].talk("Party time!");
        let dj = self.roll(self.pet_count());
        self.party = Some(Party { arriving: true, dj, ticks_left: secs(8) });
    }

    /// Puts whoever is playing behind the decks and everyone else on the floor.
    fn party_places(&mut self, dj: usize, say: &str) {
        let two = self.pet_count() == 2;
        for index in 0..self.pet_count() {
            let act = if two && index == dj { "dj" } else { "party" };
            self.pets[index].start(act, secs(60), if index == dj { say } else { "" });
        }
    }

    fn run_party(&mut self) {
        let Some(mut party) = self.party.take() else {
            return;
        };
        party.ticks_left = party.ticks_left.saturating_sub(1);
        if party.arriving {
            if party.ticks_left == 0 || self.pets.iter().all(|pet| pet.target_x.is_none()) {
                party.arriving = false;
                party.ticks_left = PARTY_TICKS;
                self.party_places(party.dj, "Drop the beat!");
                self.mark_here("party");
            }
        } else if party.ticks_left == PARTY_TICKS / 2 && self.pet_count() == 2 {
            party.dj = 1 - party.dj;
            self.party_places(party.dj, "My turn!");
        } else if party.ticks_left == 0 {
            for index in 0..self.pet_count() {
                self.pets[index].start("cheer", secs(4), if index == 0 { "Best party ever!" } else { "" });
            }
            self.store.xp += 5;
            self.mark_here("party_off");
            return;
        }
        self.party = Some(party);
    }

    /// Ends the party early and switches the lights off.
    fn stop_party(&mut self) {
        let Some(party) = self.party.take() else {
            return;
        };
        for pet in &mut self.pets {
            pet.start("walk", 0, "");
        }
        if !party.arriving {
            self.mark_here("party_off");
        }
    }

    /// Stops whatever the two are doing together: a battle or a party.
    fn stop_battle(&mut self) {
        self.stop_party();
        if self.battle.take().is_some() {
            for pet in &mut self.pets {
                pet.start("walk", 0, "");
            }
        }
    }

    fn run_battle(&mut self) {
        let Some(mut battle) = self.battle.take() else {
            return;
        };
        // Picking a buddy up or throwing it pauses the battle.
        if self.pets.iter().any(|pet| pet.held || pet.flung) {
            self.battle = Some(battle);
            return;
        }
        battle.ticks_left = battle.ticks_left.saturating_sub(1);
        let in_place = battle.arriving && self.pets.iter().all(|pet| pet.target_x.is_none());
        if battle.ticks_left > 0 && !in_place {
            self.battle = Some(battle);
            return;
        }
        let walked_over = std::mem::take(&mut battle.arriving);
        // Long enough that a pose never expires by itself; the next round replaces it.
        let held = secs(30);
        // The last hit has had its own round by now, so the result can show.
        if let Some(loser) = battle.hearts.iter().position(|left| *left == 0) {
            if battle.won {
                self.pets[0].start("hug", secs(4), "Good game!");
                self.pets[1].start("hug", secs(4), "");
            } else {
                self.pets[1 - loser].start("cheer", held, "I win!");
                self.pets[loser].start("sad", held, "Rematch...");
                battle.won = true;
                battle.ticks_left = secs(3);
                self.battle = Some(battle);
            }
            return;
        }
        let size = self.store.settings.size;
        if (self.pets[1].x - self.pets[0].x).abs() > size * 1.5 {
            // Call them back together once. Still apart after that means one cannot get there,
            // for example from the top of a window, so the battle is off.
            if walked_over {
                for pet in &mut self.pets {
                    pet.start("walk", 0, "");
                }
            } else {
                self.face_off(0.4);
                battle.arriving = true;
                battle.ticks_left = secs(8);
                self.battle = Some(battle);
            }
            return;
        }
        let (attacker, defender) = (battle.attacker, 1 - battle.attacker);
        let cheered = std::mem::take(&mut battle.cheered[attacker]);
        let damage = if cheered { 3 } else { self.roll(3) as u8 };
        battle.hearts[defender] = battle.hearts[defender].saturating_sub(damage);
        let toward = if self.pets[defender].x >= self.pets[attacker].x { 1.0 } else { -1.0 };
        let attack = if cheered { "special" } else { "fight" };
        let taken = match damage {
            0 => "wave",
            3 => "dizzy",
            _ => "bonk",
        };
        let miss = if damage == 0 { "Miss! " } else { "" };
        self.pets[attacker].start(attack, held, &hearts(battle.hearts[attacker]));
        self.pets[defender].start(taken, held, &(miss.to_string() + &hearts(battle.hearts[defender])));
        battle.ticks_left = ROUND_TICKS;
        self.pets[attacker].direction = toward;
        self.pets[defender].direction = -toward;
        battle.attacker = defender;
        self.battle = Some(battle);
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
        let world = world.around(self.pets[actor].x + size / 2.0, self.pets[actor].y + size / 2.0, size);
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
        self.gather(0);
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
        let world = world.around(self.pets[index].x + size / 2.0, self.pets[index].y + size / 2.0, size);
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
        self.unasked = false;
        let two = self.pet_count() == 2;
        self.stop_battle();
        if name == "party" {
            self.start_party();
            return;
        }
        if name == "tour" {
            if self.focusing() {
                self.pets[0].talk("Not during focus!");
                return;
            }
            self.end_ride();
            self.scene = None;
            for index in 0..self.pet_count() {
                self.start_tour(index, world);
            }
            return;
        }
        if name == "battle" {
            if two {
                self.start_battle();
            } else {
                self.pets[0].start("love", secs(4), "I need a friend");
            }
            return;
        }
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
        if name == "stage" {
            match self.stage() {
                "baby" => self.pets[0].start("sad", secs(5), "Waaa! Pick me up!"),
                "grown" => self.pets[0].start("charged", secs(5), "Power pose!"),
                _ => {
                    self.mischief(0);
                    if !self.focusing() {
                        self.pets[0].talk("Legend time!");
                        self.mark_here("fireworks");
                    }
                }
            }
            return;
        }
        if let Some(mark) = ["fireworks", "snow", "birthday"].iter().find(|known| **known == name) {
            self.celebrate(mark, "Party!");
            return;
        }
        if name == "snack" || name == "hobby" {
            self.end_ride();
            if name == "snack" {
                self.eat();
            } else {
                self.hobby();
            }
            return;
        }
        if name == "think" {
            self.ponder();
            return;
        }
        // Lets a script drop one without waiting.
        if name == "gift" {
            self.drop_gift();
            return;
        }
        if name == "mischief" || name == "mischief2" {
            self.mischief(usize::from(name == "mischief2"));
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
                "plane" => "Take off!",
                "boat" => "Ahoy!",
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

    /// Hiding them straight after a show means it got in the way. A hide at any other time is
    /// most likely a meeting, so it does not count.
    pub fn hidden_by_user(&mut self) {
        // Nothing keeps playing where nobody can see it, least of all the party beat in a meeting.
        self.stop_battle();
        if self.since_show < secs(8) {
            self.store.hides_today += 1;
        }
    }

    /// Hidden often enough today that they stop starting things. Reminders still come.
    pub fn quiet(&self) -> bool {
        self.store.hides_today >= 3
    }

    pub fn wake(&mut self) {
        self.store.hides_today = 0;
    }

    fn may_interrupt(&self) -> bool {
        !self.quiet() && !self.focusing()
    }

    pub fn focusing(&self) -> bool {
        self.calm || matches!(self.pomodoro, Some((true, _)))
    }

    pub fn toggle_calm(&mut self) {
        self.calm = !self.calm;
        self.end_ride();
        self.stop_battle();
        self.scene = None;
        self.queue.clear();
        for index in 0..self.pet_count() {
            let say = match (index, self.calm) {
                (0, true) => "Shh... focus mode",
                (0, false) => "Back to fun!",
                _ => "",
            };
            self.pets[index].start("walk", 0, say);
            self.pets[index].say_ticks = secs(3);
        }
    }

    /// Fills the bottom of the screen while they sail, and drains it when they stop.
    fn tide(&mut self, world: &World) {
        let size = self.store.settings.size;
        let pet = &self.pets[0];
        let floor = world.around(pet.x + size / 2.0, pet.y + size / 2.0, size).floor;
        let sailing = pet.act == "boat" && !pet.held && !self.unasked && pet.y + size >= floor - 4.0;
        if sailing == self.afloat {
            return;
        }
        self.afloat = sailing;
        let surface = floor - (size * 0.35).max(40.0);
        let kind = if sailing { sea_of(&self.store.settings.skins[0]) } else { "sea_off" };
        self.marks.push((kind, self.pets[0].x + size / 2.0, surface));
    }

    /// While focusing, each buddy goes to the bottom right of its own screen and stays there.
    fn sit_quietly(&mut self, world: &World) {
        let size = self.store.settings.size;
        for index in 0..self.pet_count() {
            let area = self.area_of(index, world);
            // Side by side, so two on one screen do not sit on top of each other.
            let corner = (area.left + area.width - size * (1.05 + index as f64 * 0.8)).max(area.left);
            let pet = &mut self.pets[index];
            // Anything other than walking is a reaction still playing out.
            if pet.held || pet.flung || pet.fall_speed != 0.0 || pet.target_x.is_some() || pet.act != "walk" {
                continue;
            }
            // On top of a window there is no way to the corner, so it sits where it is.
            let on_window = !pet.airborne && pet.y + size < area.top + area.height - 4.0;
            if !on_window && (pet.x - corner).abs() > 2.0 {
                pet.target_x = Some(corner);
            } else {
                pet.start("sit", u32::MAX, "");
                pet.direction = -1.0;
            }
        }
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
            && self.battle.is_none()
            && self.party.is_none()
            && self.pets[..self.pet_count()].iter().all(|pet| {
                !pet.held && !pet.flung && !pet.gliding && pet.tour.is_none() && pet.act == "walk" && pet.target_x.is_none() && pet.fall_speed == 0.0
            })
    }

    fn entertain(&mut self, world: &World) {
        if !self.store.settings.entertain || !self.may_interrupt() || !self.free() {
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
        self.since_show = 0;
        const SOLO: &[&str] = &[
            "dance", "sing", "stunt", "bike", "car", "swing", "skate", "balloon", "read", "run",
            "sit", "wave", "love", "climb", "chase", "roll", "bamboo", "nap", "guitar", "kite",
            "umbrella", "fish", "football", "yoga", "coffee", "bubbles", "cake", "plane", "boat", "special",
            "special", "special", "tour", "tour", "tour", "tour", "snack", "snack", "hobby", "hobby", "hobby", "think", "think", "think", "think",
        ];
        const TOGETHER: &[&str] =
            &["fight", "hug", "highfive", "dance", "sing", "bike", "car", "swing", "plane", "boat", "tour", "tour"];
        // A show they start themselves never pulls one of them off its monitor.
        let together = self.pet_count() == 2 && self.same_screen() && self.roll(2) == 0;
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
                self.unasked = true;
                return;
            }
        }
        // A signature story needs both, and starting one unasked must not pull a buddy across.
        if choice == "special" && !self.same_screen() {
            choice = "stunt";
        }
        // Take turns, so both characters get to tell their story.
        if choice == "special" && self.roll(2) == 1 {
            choice = "special2";
        }
        self.trick(choice, world);
        self.unasked = true;
    }

    fn timers(&mut self) {
        self.ticks = self.ticks.wrapping_add(1);
        let (water, rest) = (self.store.settings.water_minutes, self.store.settings.break_minutes);
        let quiet = self.focusing();
        let timed_focus = matches!(self.pomodoro, Some((true, _)));
        if water > 0 && !timed_focus {
            self.water_left = self.water_left.saturating_sub(1);
            if self.water_left == 0 {
                self.water_left = secs(water * 60);
                self.react("water");
            }
        }
        if rest > 0 && !timed_focus {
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
        self.screens.clone_from(&world.screens);
        self.timers();
        self.since_show = self.since_show.saturating_add(1);
        self.gift_timer();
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
        let marks = &mut self.marks;
        let crashed = self.pets[..count]
            .iter_mut()
            .enumerate()
            .filter(|(index, pet)| !(riding && *index == 1) && pet.tour.is_none())
            .filter_map(|(index, pet)| {
                let half = settings.size / 2.0;
                let world = &world.around(pet.x + half, pet.y + half, settings.size);
                if pet.flung && !pet.held {
                    let style = style(&settings.skins[index]);
                    if let Some((x, y)) = fly(pet, settings.size, world, style) {
                        marks.push((crack_of(&settings.skins[index]), x, y));
                    }
                    return None;
                }
                let hard = step(pet, settings, world, settings.skins[index] == "dragon");
                if hard {
                    marks.push((crack_of(&settings.skins[index]), pet.x + half, pet.y + settings.size));
                }
                hard.then_some(index)
            })
            .collect();

        for index in 0..count {
            if self.pets[index].tour.is_some() {
                self.run_tour(index);
            }
        }
        self.run_ride();
        self.run_scene(world);
        self.run_battle();
        self.run_party();
        self.tide(world);
        if self.focusing() {
            self.sit_quietly(world);
        }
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
                    "plane" => "We're flying!",
                    "boat" => "All aboard!",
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
        let touring = self.pets.iter().any(|pet| pet.tour.is_some());
        if self.scene.is_some() || self.battle.is_some() || self.party.is_some() || self.focusing() || touring {
            self.bump_wait = secs(8);
            return;
        }
        let size = self.store.settings.size;
        let gap = self.pets[1].x - self.pets[0].x;
        let level = (self.pets[1].y - self.pets[0].y).abs() < 10.0;
        let settled = self.pets.iter().all(|pet| pet.target_x.is_none() && !pet.held && !pet.flung);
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
        World { left: 0.0, right: 1500.0, top: 30.0, floor: 900.0, windows, cursor_x: 0.0, screens: vec![] }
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
    fn a_tour_visits_every_corner_on_screen_and_ends_on_the_ground() {
        let world = world(vec![]);
        let (right, floor) = (world.right - SIZE, world.floor - SIZE);
        let mut sides = std::collections::HashSet::new();
        for seed in 0..20 {
            let mut brain = brain();
            brain.random = seed * 7919 + 1;
            brain.trick("tour", &world);
            let mut corners = std::collections::HashSet::new();
            for _ in 0..secs(90) {
                brain.tick(&world);
                let pet = &brain.pets[0];
                for (name, x, y) in [("bl", 0.0, floor), ("br", right, floor), ("tr", right, world.top), ("tl", 0.0, world.top)] {
                    if (pet.x - x).abs() < 3.0 && (pet.y - y).abs() < 3.0 {
                        corners.insert(name);
                    }
                }
                sides.insert(pet.side);
                let (window_x, window_y) = window_corner(pet, SIZE, world.top);
                assert!(window_y >= world.top - 0.01, "window above the screen");
                match pet.side {
                    "right" => assert!(window_x + SIZE * 1.5 <= world.right + 0.01),
                    "left" => assert!(window_x >= world.left - 0.01),
                    _ => {}
                }
            }
            assert_eq!(corners.len(), 4, "seed {seed} saw only {corners:?}");
            assert!(brain.pets[0].tour.is_none(), "seed {seed} never ended");
        }
        assert_eq!(sides.len(), 4, "walked on {sides:?}");
    }

    #[test]
    fn grabbing_a_buddy_off_the_ceiling_brings_it_down() {
        let world = world(vec![]);
        let mut brain = brain();
        brain.trick("tour", &world);
        until(&mut brain, &world, |brain| brain.pets[0].y < world.top + 50.0);
        brain.grab(0, true);
        brain.grab(0, false);
        assert!(brain.pets[0].tour.is_none() && brain.pets[0].side.is_empty() && !brain.pets[0].leaping);
        until(&mut brain, &world, |brain| brain.pets[0].y == world.floor - SIZE);
    }

    #[test]
    fn a_dragon_tours_on_its_wings_and_the_others_have_their_own_shortcut() {
        let mut lines: Vec<&str> = SKINS.iter().map(|skin| shortcut(skin).1).collect();
        lines.sort_unstable();
        lines.dedup();
        assert_eq!(lines.len(), SKINS.len());

        let world = world(vec![]);
        let mut brain = brain();
        brain.store.settings.skins[0] = "dragon".into();
        brain.trick("tour", &world);
        for _ in 0..secs(60) {
            brain.tick(&world);
            assert!(brain.pets[0].side.is_empty(), "a dragon never walks on a wall");
        }
    }

    #[test]
    fn a_tour_stays_on_its_own_monitor() {
        let laptop = Rect { left: 0.0, top: 30.0, width: 1500.0, height: 870.0 };
        let monitor = Rect { left: 1500.0, top: 0.0, width: 1920.0, height: 1080.0 };
        let mut brain = brain();
        let mut both = world(vec![]);
        both.screens = vec![laptop, monitor];
        brain.tick(&both);
        drop_from(&mut brain, 2000.0, 100.0);
        run(&mut brain, &both, 300);
        brain.trick("tour", &both);
        while brain.pets[0].tour.is_some() {
            brain.tick(&both);
            let pet = &brain.pets[0];
            assert!((1500.0..=3420.0 - SIZE).contains(&pet.x), "left its monitor at {}", pet.x);
            assert!((0.0..=1080.0 - SIZE).contains(&pet.y));
        }
    }

    #[test]
    fn a_buddy_on_another_monitor_tours_without_a_rope() {
        let laptop = Rect { left: 0.0, top: 30.0, width: 1500.0, height: 870.0 };
        let monitor = Rect { left: 1500.0, top: 0.0, width: 1920.0, height: 1080.0 };
        let mut both = world(vec![]);
        both.screens = vec![laptop, monitor];
        let mut ropes = 0;
        for seed in 0..10 {
            let mut brain = brain();
            brain.random = seed * 7919 + 1;
            brain.tick(&both);
            (brain.pets[0].x, brain.pets[1].x) = (300.0, 2400.0);
            brain.trick("tour", &both);
            // Once its round is over the first one is free to walk across and join the other.
            while brain.pets[0].tour.is_some() {
                brain.tick(&both);
                for rope in brain.ropes.drain(..) {
                    assert!(rope.from.0 <= 1500.0 && rope.to.0 <= 1500.0, "a rope on the other monitor");
                    ropes += 1;
                }
                assert!(brain.pets[1].act != "zip", "zipping on nothing");
            }
        }
        assert!(ropes > 0);
    }

    #[test]
    fn a_web_slinger_swings_on_a_web_and_stays_on_the_screen() {
        let world = world(vec![]);
        for seed in 0..10 {
            let mut brain = brain();
            brain.random = seed * 7919 + 1;
            brain.store.settings.skins[0] = "spiderkid".into();
            brain.trick("tour", &world);
            let (mut swings, mut hangs) = (0, 0);
            while brain.pets[0].tour.is_some() {
                brain.tick(&world);
                let pet = &brain.pets[0];
                assert!((0.0..=world.right - SIZE).contains(&pet.x));
                assert!((world.top..=world.floor - SIZE).contains(&pet.y), "at {}", pet.y);
                assert!(!pet.leaping && pet.act != "balloon", "it only uses webs and walls");
                // The second buddy tours too, with ropes of its own.
                for rope in brain.ropes.drain(..).filter(|rope| rope.kind == "sea_spiderkid") {
                    swings += usize::from(!rope.swing.is_empty());
                    hangs += usize::from(rope.reel);
                }
            }
            assert!(swings > 0 && hangs == 1, "seed {seed}: {swings} swings, {hangs} hangs");
        }
    }

    #[test]
    fn a_web_swing_lifts_off_the_floor_on_any_screen() {
        for (width, height) in [(1920.0, 1050.0), (1512.0, 944.0), (1100.0, 700.0), (2560.0, 700.0)] {
            let area = Rect { left: 100.0, top: 30.0, width, height };
            let (right, floor) = (area.left + width - SIZE, area.top + height - SIZE);
            let (bottom_left, bottom_right) = ((area.left, floor), (right, floor));
            let (top_left, top_right) = ((area.left, area.top), (right, area.top));
            for (from, to) in [
                (bottom_left, bottom_right),
                (bottom_right, bottom_left),
                (top_left, top_right),
                (bottom_left, top_right),
                (top_right, bottom_left),
                ((600.0, floor), top_left),
            ] {
                let at = |share| swing_point(area, SIZE, from, to, share);
                for (share, end) in [(0.0, from), (1.0, to)] {
                    let point = at(share);
                    assert!((point.0 - end.0).abs() < 2.0 && (point.1 - end.1).abs() < 2.0, "{point:?} is not {end:?}");
                }
                assert!(at(0.5).1 <= floor - SIZE, "slides along the floor on {width}x{height} {from:?}->{to:?}");
            }
        }
    }

    #[test]
    fn nothing_hangs_from_a_line_with_screen_effects_off() {
        let world = world(vec![]);
        for seed in 0..10 {
            let mut brain = brain();
            brain.random = seed * 7919 + 1;
            brain.store.settings.refresh_effect = false;
            brain.store.settings.skins[0] = "spiderkid".into();
            brain.trick("tour", &world);
            while brain.pets[0].tour.is_some() {
                brain.tick(&world);
                assert!(brain.ropes.is_empty() && brain.pets.iter().all(|pet| pet.act != "zip"));
            }
        }
    }

    #[test]
    fn a_battle_has_a_winner_and_ignores_hook_events() {
        let mut brain = brain();
        let world = world(vec![]);
        brain.trick("battle", &world);
        until(&mut brain, &world, |b| b.pets.iter().any(|pet| pet.act == "fight"));
        brain.react("done");
        assert!(brain.battle.is_some());
        // The finishing hit is shown before the result.
        until(&mut brain, &world, |b| b.pets.iter().any(|pet| pet.say == hearts(0)));
        until(&mut brain, &world, |b| b.pets.iter().any(|pet| pet.say == "I win!"));
        until(&mut brain, &world, |b| b.pets.iter().all(|pet| pet.act == "hug"));
        assert!(brain.battle.is_none());
    }

    #[test]
    fn cheering_powers_up_and_a_permission_prompt_stops_the_battle() {
        let mut brain = brain();
        let world = world(vec![]);
        brain.trick("battle", &world);
        brain.grab(1, true);
        brain.grab(1, false);
        brain.poke(1);
        let clicked_at = brain.pets[1].x;
        run(&mut brain, &world, secs(1));
        assert_eq!(brain.pets[1].x, clicked_at);
        until(&mut brain, &world, |b| b.pets[1].act == "special");
        brain.react("permission");
        assert!(brain.battle.is_none());
        assert!(brain.pets.iter().all(|pet| pet.act == "alert"));
    }

    fn throw(brain: &mut Brain, speed_x: f64, speed_y: f64) {
        brain.grab(0, true);
        brain.pets[0].x = 600.0;
        brain.pets[0].y = 400.0;
        brain.grab(0, false);
        brain.fling(0, speed_x, speed_y);
    }

    #[test]
    fn every_thrown_character_comes_to_rest_on_the_screen() {
        for skin in SKINS {
            let mut brain = brain();
            let world = world(vec![]);
            brain.store.settings.skins[0] = skin.to_string();
            throw(&mut brain, 200.0, -200.0);
            assert!(brain.pets[0].flung, "{skin}");
            for _ in 0..secs(30) {
                brain.tick(&world);
                let pet = &brain.pets[0];
                assert!((0.0..=1500.0 - SIZE).contains(&pet.x), "{skin} x={}", pet.x);
                assert!((30.0..=900.0 - SIZE).contains(&pet.y), "{skin} y={}", pet.y);
                if !pet.flung {
                    break;
                }
            }
            assert!(!brain.pets[0].flung, "{skin} is still flying");
            assert_eq!(brain.pets[0].y, 900.0 - SIZE, "{skin}");
        }
    }

    #[test]
    fn a_slow_release_is_only_a_drop() {
        let mut brain = brain();
        throw(&mut brain, 2.0, 2.0);
        assert!(!brain.pets[0].flung);
    }

    #[test]
    fn a_koala_grabs_the_wall_and_a_hard_hit_cracks_the_screen_once() {
        let mut brain = brain();
        let world = world(vec![]);
        brain.store.settings.skins[0] = "koala".into();
        throw(&mut brain, -60.0, -10.0);
        until(&mut brain, &world, |b| b.pets[0].say == "Hugging the wall");
        let held_at = (brain.pets[0].x, brain.pets[0].y);
        run(&mut brain, &world, secs(2));
        assert_eq!((brain.pets[0].x, brain.pets[0].y), held_at);
        until(&mut brain, &world, |b| !b.pets[0].flung);
        assert_eq!(brain.marks.iter().filter(|mark| mark.0 == "crack_koala").count(), 1);
    }

    #[test]
    fn every_character_has_its_own_mischief() {
        let marks: std::collections::HashSet<&str> = SKINS.iter().map(|skin| style(skin).mark).collect();
        assert_eq!(marks.len(), SKINS.len());
        let page = include_str!("../../src/fx.html");
        for mark in marks.iter().copied().chain([style("custom:me").mark]) {
            assert!(page.contains(&format!("{mark}:")), "fx.html cannot draw {mark}");
        }
        let mut brain = brain();
        let world = world(vec![]);
        brain.trick("mischief", &world);
        assert_eq!(brain.marks.len(), 1);
        brain.toggle_pomodoro();
        brain.trick("mischief", &world);
        assert_eq!(brain.marks.len(), 1);
    }

    #[test]
    fn hiding_straight_after_shows_keeps_them_quiet_for_the_day() {
        let mut brain = brain();
        brain.hidden_by_user();
        assert_eq!(brain.store.hides_today, 0, "a hide with no show before it is a meeting");
        for _ in 0..3 {
            brain.since_show = 0;
            brain.hidden_by_user();
        }
        assert!(brain.quiet() && !brain.may_interrupt());
        brain.wake();
        assert!(brain.may_interrupt());
    }

    #[test]
    fn data_saved_by_the_released_app_still_loads() {
        let old = r#"{"settings":{"version":2,"skins":["panda","boy"]},"xp":549,"todos":[{"text":"ship","done":false}]}"#;
        let store: Store = serde_json::from_str(old).unwrap();
        assert_eq!((store.xp, store.todos.len(), store.hides_today), (549, 1, 0));
    }

    #[test]
    fn a_gift_lands_twice_a_day_and_opening_it_fills_the_album() {
        let mut brain = brain();
        let world = world(vec![]);
        brain.pets[1].x = 1200.0;
        brain.store.settings.two_pets = false;
        brain.wear_item("👑");
        assert_eq!(brain.store.topper, "", "not found yet");
        for _ in 0..2 {
            brain.next_gift = 0;
            until(&mut brain, &world, |b| b.store.gift_waiting);
            brain.grab(0, true);
            brain.grab(0, false);
            brain.poke(0);
            assert!(!brain.store.gift_waiting);
        }
        assert_eq!(brain.store.album.values().sum::<u32>(), 2);
        brain.next_gift = 0;
        run(&mut brain, &world, secs(60));
        assert!(!brain.store.gift_waiting, "two a day");
        let found = brain.store.album.keys().next().unwrap().clone();
        brain.wear_item(&found);
        assert_eq!(brain.store.topper, found);
    }

    #[test]
    fn every_item_is_different() {
        let pictures: std::collections::HashSet<&str> = ITEMS.iter().map(|item| item.0).collect();
        assert_eq!((ITEMS.len(), pictures.len()), (40, 40));
    }

    #[test]
    fn buddies_grow_with_the_days_they_are_used() {
        let mut brain = brain();
        let mut said = Vec::new();
        for day in 1..=14 {
            brain.set_clock(day, 12 * 60);
            said.push((brain.stage(), brain.pets[0].say.clone()));
        }
        assert_eq!(said[0].0, "baby");
        assert_eq!(said[2], ("grown", "I grew up!".to_string()));
        assert_eq!(said[13], ("legend", "I'm a LEGEND now!".to_string()));

        let mut old = Store { xp: 549, ..Store::default() };
        old.upgrade();
        assert_eq!(old.days, GROWN_DAYS);
    }

    #[test]
    fn a_festival_is_celebrated_once_a_day_unless_quiet() {
        let mut brain = brain();
        brain.set_date(2027, 10, 29);
        brain.set_clock(1, 12 * 60);
        brain.set_clock(1, 12 * 60 + 1);
        assert_eq!(brain.marks.len(), 1);
        assert_eq!(brain.marks[0].0, "fireworks");
        assert_eq!(brain.topper(), "🪔");
        brain.store.topper = "🐸".into();
        assert_eq!(brain.topper(), "🐸");

        brain.marks.clear();
        brain.say_all("walk", 0, "");
        brain.store.hides_today = 3;
        brain.store.festival_day = 0;
        brain.set_clock(1, 12 * 60 + 2);
        assert!(brain.marks.is_empty());

        assert_eq!(festival((2027, 3, 4), "03-04").unwrap().0, "birthday");
        assert!(festival((2027, 3, 4), "").is_none());
        let page = include_str!("../../src/fx.html");
        for mark in ["fireworks", "snow", "birthday", "confetti"] {
            assert!(page.contains(&format!("{mark}:")), "fx.html cannot draw {mark}");
        }
    }

    #[test]
    fn a_buddy_lives_on_the_monitor_it_is_dropped_on() {
        let laptop = Rect { left: 0.0, top: 30.0, width: 1500.0, height: 870.0 };
        let monitor = Rect { left: -1920.0, top: -100.0, width: 1920.0, height: 1050.0 };
        let mut brain = brain();
        let mut both = world(vec![]);
        both.screens = vec![laptop, monitor];
        brain.tick(&both);
        drop_from(&mut brain, -900.0, 100.0);
        run(&mut brain, &both, 300);
        assert_eq!(brain.pets[0].y, 950.0 - SIZE);
        assert!((-1920.0..=-SIZE).contains(&brain.pets[0].x));
        assert!(!brain.same_screen());

        brain.trick("battle", &both);
        assert!(brain.same_screen(), "the other one comes over");
        until(&mut brain, &both, |b| b.pets.iter().any(|pet| pet.act == "fight"));
        assert!(brain.pets.iter().all(|pet| pet.x < 0.0));

        // Unplugged.
        brain.trick("walk", &both);
        let alone = world(vec![]);
        run(&mut brain, &alone, 300);
        for pet in &brain.pets {
            assert!((0.0..=1500.0 - SIZE).contains(&pet.x));
            assert_eq!(pet.y, 900.0 - SIZE);
        }
    }

    #[test]
    fn tic_tac_toe_is_fair_and_can_be_won() {
        for [a, b, c] in LINES {
            let mut board = [0; 9];
            (board[a], board[b], board[c]) = (1, 1, 1);
            assert_eq!(winner(&board), 1);
        }
        assert_eq!(winner(&[1, 2, 1, 1, 2, 2, 2, 1, 1]), 3);
        let mut brain = brain();
        let mut results = [0; 4];
        for game in 0..400 {
            let mut board = [0; 9];
            let result = loop {
                let free: Vec<usize> = (0..9).filter(|&cell| board[cell] == 0).collect();
                let cell = finishing_cell(&board, 1).unwrap_or(free[(game * 7 + free.len() * 3) % free.len()]);
                board[cell] = 1;
                let before = board;
                let result = brain.tic_tac_toe(&mut board);
                assert!((0..9).all(|cell| before[cell] == 0 || board[cell] == before[cell]), "took a used cell");
                if result != 0 {
                    break result;
                }
            };
            results[result as usize] += 1;
        }
        assert!(results[1] > 0 && results[2] > 0, "{results:?}");
    }

    #[test]
    fn their_own_shows_never_pull_a_buddy_off_its_monitor() {
        let mut brain = brain();
        brain.store.settings.entertain = true;
        brain.store.settings.pace = "party".into();
        let mut both = world(vec![]);
        both.screens = vec![
            Rect { left: 0.0, top: 30.0, width: 1500.0, height: 870.0 },
            Rect { left: 2000.0, top: 30.0, width: 1920.0, height: 870.0 },
        ];
        brain.pets[0].x = 300.0;
        brain.pets[1].x = 2500.0;
        for tick in 0..secs(600) {
            brain.tick(&both);
            assert_eq!((brain.screen_of(0), brain.screen_of(1)), (0, 1), "tick {tick} {}", brain.pets[0].act);
        }
    }

    #[test]
    fn a_buddy_walks_between_side_by_side_monitors() {
        let mut brain = brain();
        brain.store.settings.two_pets = false;
        let mut both = world(vec![]);
        // The second screen's floor is lower, as with a taller monitor.
        both.screens = vec![
            Rect { left: 0.0, top: 30.0, width: 1500.0, height: 870.0 },
            Rect { left: 1500.0, top: 30.0, width: 1920.0, height: 970.0 },
        ];
        brain.pets[0].x = 1200.0;
        brain.pets[0].direction = 1.0;
        until(&mut brain, &both, |b| b.pets[0].x > 1700.0 && b.pets[0].y == 1000.0 - SIZE);

        brain.pets[0].direction = -1.0;
        until(&mut brain, &both, |b| b.pets[0].x < 1200.0 && b.pets[0].y == 900.0 - SIZE);
    }

    #[test]
    fn a_hard_throw_crosses_to_the_next_monitor() {
        let mut brain = brain();
        brain.store.settings.two_pets = false;
        let mut both = world(vec![]);
        both.screens = vec![
            Rect { left: 0.0, top: 30.0, width: 1500.0, height: 870.0 },
            Rect { left: 1500.0, top: 30.0, width: 1920.0, height: 970.0 },
        ];
        brain.grab(0, true);
        (brain.pets[0].x, brain.pets[0].y) = (1100.0, 400.0);
        brain.grab(0, false);
        brain.fling(0, 40.0, -20.0);
        until(&mut brain, &both, |b| !b.pets[0].flung);
        assert!(brain.pets[0].x > 1500.0, "x={}", brain.pets[0].x);
        assert_eq!(brain.pets[0].y, 1000.0 - SIZE);
    }

    #[test]
    fn every_character_has_its_own_favourites() {
        let foods: std::collections::HashSet<&str> = SKINS.iter().map(|skin| snack(skin)).collect();
        assert_eq!(foods.len(), SKINS.len());
        for skin in SKINS {
            assert!(ACTS.contains(&favourite(skin).hobby.0), "{skin}");
            assert!(ACTS.contains(&favourite(skin).eating), "{skin}");
        }
        let mut brain = brain();
        brain.store.settings.skins = ["panda".into(), "bunny".into()];
        brain.feed();
        assert_eq!((brain.pets[0].act, brain.pets[0].say.as_str()), ("bamboo", "Bamboo! I love bamboo!"));
        assert_eq!((brain.pets[1].act, brain.pets[1].say.as_str()), ("eat", "Crunchy carrot!"));
        brain.trick("hobby", &world(vec![]));
        assert_eq!((brain.pets[0].act, brain.pets[1].act), ("roll", "stunt"));
    }

    #[test]
    fn focus_mode_keeps_both_in_the_corner_whatever_happens() {
        let mut brain = brain();
        brain.store.settings.entertain = true;
        brain.store.settings.pace = "party".into();
        let world = world(vec![]);
        brain.toggle_calm();
        run(&mut brain, &world, secs(20));
        for tick in 0..secs(120) {
            if tick % secs(5) == 0 {
                for event in ["working", "done", "code_app", "plugged", "cpu_high"] {
                    brain.react(event);
                }
            }
            brain.tick(&world);
            assert!(brain.pets.iter().all(|pet| pet.act == "sit"), "tick {tick}");
        }
        let right = 1500.0 - SIZE * 1.05;
        assert!((brain.pets[0].x - right).abs() < 3.0 && brain.pets[1].x < brain.pets[0].x);

        brain.react("permission");
        assert_eq!(brain.pets[0].act, "alert");
        until(&mut brain, &world, |b| b.pets[0].act == "sit");
        brain.toggle_calm();
        brain.tick(&world);
        assert_eq!(brain.pets[0].act, "walk");
    }

    #[test]
    fn every_character_cracks_the_screen_its_own_way() {
        let shapes: std::collections::HashSet<&str> = SKINS.iter().map(|skin| crack_of(skin)).collect();
        assert_eq!(shapes.len(), SKINS.len());
        let page = include_str!("../../src/fx.html");
        for shape in shapes.iter().copied().chain([crack_of("custom:me")]) {
            assert!(page.contains(&format!("{shape}:")), "fx.html cannot draw {shape}");
        }
        let mut brain = brain();
        brain.store.settings.skins[0] = "cat".into();
        drop_from(&mut brain, 200.0, 100.0);
        run(&mut brain, &world(vec![]), 100);
        assert!(brain.marks.iter().any(|mark| mark.0 == "crack_cat"), "a big drop cracks too");
    }

    #[test]
    fn every_character_wonders_about_its_own_things() {
        let first: std::collections::HashSet<&str> = SKINS.iter().map(|skin| thoughts(skin)[0]).collect();
        assert_eq!(first.len(), SKINS.len());
        for line in SKINS.iter().flat_map(|skin| thoughts(skin)) {
            assert!(line.chars().count() <= 26, "too long for the bubble: {line}");
        }
        let mut brain = brain();
        brain.trick("think", &world(vec![]));
        let thinker = brain.pets.iter().find(|pet| pet.act == "think").expect("one is thinking");
        assert!(!thinker.say.is_empty());
    }

    #[test]
    fn a_party_lights_up_swaps_the_dj_and_switches_off() {
        let mut brain = brain();
        let world = world(vec![]);
        let lights = |brain: &Brain| brain.marks.iter().map(|mark| mark.0).collect::<Vec<_>>();
        brain.trick("party", &world);
        until(&mut brain, &world, |b| b.pets.iter().any(|pet| pet.act == "dj"));
        assert_eq!(lights(&brain), ["party"]);
        brain.react("done");
        assert!(brain.party.is_some(), "coding events do not end it");
        let first = brain.pets.iter().position(|pet| pet.act == "dj").unwrap();
        until(&mut brain, &world, |b| b.pets[1 - first].act == "dj");
        until(&mut brain, &world, |b| b.party.is_none());
        assert_eq!(lights(&brain), ["party", "party_off"]);

        for stop in ["permission", "grab", "calm"] {
            brain.marks.clear();
            brain.trick("party", &world);
            until(&mut brain, &world, |b| b.pets.iter().any(|pet| pet.act == "dj"));
            match stop {
                "grab" => brain.grab(0, true),
                "calm" => brain.toggle_calm(),
                _ => brain.react(stop),
            }
            assert_eq!(lights(&brain), ["party", "party_off"], "{stop}");
            brain.grab(0, false);
        }
        brain.marks.clear();
        brain.trick("party", &world);
        assert!(brain.party.is_none() && brain.marks.is_empty(), "not during focus");
    }

    #[test]
    fn hiding_ends_the_party() {
        let mut brain = brain();
        let world = world(vec![]);
        brain.trick("party", &world);
        until(&mut brain, &world, |b| b.pets.iter().any(|pet| pet.act == "dj"));
        brain.hidden_by_user();
        assert!(brain.party.is_none());
        assert_eq!(brain.marks.last().unwrap().0, "party_off");
    }

    #[test]
    fn two_fly_and_come_down_without_a_fall() {
        let mut brain = brain();
        let world = world(vec![]);
        brain.trick("plane", &world);
        until(&mut brain, &world, |b| b.riding);
        until(&mut brain, &world, |b| b.pets[0].y < 500.0);
        for _ in 0..secs(20) {
            brain.tick(&world);
            for pet in &brain.pets {
                assert!(!matches!(look(pet, SIZE, 900.0), "falling" | "dizzy"));
            }
        }
        assert!(brain.pets.iter().all(|pet| pet.y == 900.0 - SIZE));
    }

    #[test]
    fn every_character_sails_its_own_sea_in_its_own_boat() {
        let seas: std::collections::HashSet<&str> = SKINS.iter().map(|skin| sea_of(skin)).collect();
        assert_eq!(seas.len(), SKINS.len());
        let (fx, page) = (include_str!("../../src/fx.html"), include_str!("../../src/index.html"));
        for skin in SKINS.iter().copied().chain(["custom"]) {
            assert!(fx.contains(&format!("sea_{skin}:")), "fx.html has no sea for {skin}");
            assert!(page.contains(&format!("thing t-{skin}")), "no boat for {skin}");
        }
        let mut brain = brain();
        brain.store.settings.two_pets = false;
        brain.store.settings.skins[0] = "bear".into();
        let world = world(vec![]);
        brain.trick("boat", &world);
        brain.tick(&world);
        assert_eq!(brain.marks.last().unwrap().0, "sea_bear");
        brain.trick("walk", &world);
        brain.tick(&world);
        assert_eq!(brain.marks.last().unwrap().0, "sea_off");

        // A boat of their own choosing stays in their own little window.
        brain.marks.clear();
        brain.store.settings.two_pets = true;
        brain.store.settings.entertain = true;
        brain.store.settings.pace = "party".into();
        for _ in 0..secs(1200) {
            brain.tick(&world);
        }
        assert!(brain.marks.iter().all(|mark| !mark.0.starts_with("sea_")));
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
            // Walking to the corner or sitting in it, never a show or a reminder.
            assert!(matches!(brain.pets[0].act, "walk" | "sit"), "{}", brain.pets[0].act);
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
