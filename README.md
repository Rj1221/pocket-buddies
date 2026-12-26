# 🐾 Pocket Buddies

Two chubby companions that live on your screen. They walk, sit on your windows, ride a bike
together, swing, sing, squabble and hug it out, and they cheer you on while you work.

![A dragon and a panda battle, the panda wins, and they hug](docs/battle.gif)

**Free, for macOS and Windows: [download the latest release](../../releases/latest).**

## What they do

- **Play:** dance, sing, stunts, bike, car, swing, skateboard, balloon, reading, rolling, bamboo,
  guitar, kite, umbrella, fishing, football, yoga, coffee, bubbles, cake, high five, hug, fight
  (which always ends in a hug), and a "bonk!" when they walk into each other
- **Battle:** pick it in the dashboard. They take turns hitting until one runs out of hearts.
  Click your favourite to cheer it on, and its next hit is its signature move
- **Throw:** let go of one while still moving and it flies. Each character flies its own way (the
  dragon glides, the koala hugs the wall), and each breaks the screen in its own shape on impact
- **Mischief:** every character leaves its own mess on your screen, from cake splats to paw prints.
  It fades in a few seconds, and Ctrl+Alt+P clears it at once
- **Gifts:** a box parachutes in up to twice a day. Open it to fill a 40 item album, some of them
  rare, and wear what you find
- **Grow up:** they start as babies, grow up on day 3 and turn legend on day 14, with a new move
  each time
- **Festivals:** fireworks for Diwali and New Year, snow in December, a cake on your birthday
- **Quiet when asked:** hide them a few times just after they start something and they keep to
  themselves for the day
- **Tic-tac-toe:** play your buddy from the dashboard. It can be beaten
- **Favourites:** every character has its own food and pastime. The panda loves bamboo, the bunny
  wants carrots, the bear goes fishing
- **Focus mode:** they walk to the corner and sit quietly. Only permission prompts, meetings and
  health reminders reach you
- **Deep thoughts:** now and then one stops to wonder about something only its kind would
- **Adventure:** they climb the walls, walk the ceiling and cross the screen between its
  corners, by their own rope (honey for the bear, bamboo for the panda), a spinning jump or a
  balloon. Grab one and it drops. The dragon flies the whole way.
- **DJ party:** one takes the decks, the other hits the floor, then they swap. Disco ball,
  spotlights and a light-up floor, and every character has its own dance. Turn on sound for a beat
- **Fly and sail:** every character has its own craft (a honey barrel, a bamboo raft, a rocket, a
  swan) on its own sea, and Ship fills the bottom of the screen with it
- **React:** pick one up, lift it high, drop it. A big fall ripples the whole screen. Plug the
  charger in and lightning strikes; pull it out and they run flat
- **Ride together:** one starts pedalling, the other runs over and hops on
- **Help:** water and break reminders, meeting reminders, focus timer, to-do list, daily missions
- **Grow:** feed them, earn XP, unlock a hat, glasses, a cape and a crown
- **Yours:** seventeen original characters (panda, cats, bunny, shiba, red panda, fox, bear, koala,
  dragon, dinosaur, a web-swinging spider-hoodie kid and more), your own pictures as characters, size, speed, rules of your own

## Install

Download the installer from the [Releases](../../releases) page.

The app is not code-signed yet, so your computer warns you the first time:

- **macOS:** drag it to Applications and open it once. macOS blocks it, so go to **System Settings →
  Privacy & Security**, scroll down and choose **Open Anyway**. If macOS instead says the app is
  damaged, run `xattr -dr com.apple.quarantine "/Applications/Pocket Buddies.app"` in Terminal.
- **Windows:** on the blue SmartScreen window, choose **More info → Run anyway**.

On macOS buddies can walk, and be thrown, between side by side monitors. On Windows they stay on the main monitor.

Windows support is new and has had far less testing than macOS. Please report problems.

## Using it

- **Right-click a buddy** to open the dashboard (also in the menu bar / tray icon)
- **Drag** to move, **click** to pet
- **Ctrl+Alt+P** hides them for meetings and screen sharing

## Your own character

Use "Make your own buddy" in the dashboard. For different pictures per action, put files such as
`walk.png`, `dance.gif` or `sleep.png` in `~/.desktop-pet/characters/<name>/`.
Only use pictures you have the right to use.

## Privacy

The app reads the names and positions of open app windows (never their titles or contents), how long
you have been idle, your battery level and whether the charger is plugged in. It needs no keyboard or screen-recording access, and it
sends nothing over the network. Your settings and notes stay in `~/.desktop-pet/`.

## Optional: react to Claude Code (macOS and Linux)

`bin/pet-hook.sh` turns Claude Code hook events into buddy reactions. Add it to the `hooks` section
of `~/.claude/settings.json` yourself; the app never changes that file.

| Hook event | Matcher | Command |
|---|---|---|
| `UserPromptSubmit` | | `/path/to/bin/pet-hook.sh working` |
| `PermissionRequest` | | `/path/to/bin/pet-hook.sh permission` |
| `Stop` | | `/path/to/bin/pet-hook.sh done` |
| `PostToolUse` | `Bash` | `/path/to/bin/pet-hook.sh tool_ok` |
| `PostToolUseFailure` | `Bash` | `/path/to/bin/pet-hook.sh tool_failed` |

Any script can talk to the buddies by appending a word to `~/.desktop-pet/events`, for example
`echo trick:bike >> ~/.desktop-pet/events`.

## Build from source

You need [Node.js](https://nodejs.org) and [Rust](https://rustup.rs).

```bash
npm ci
npm run dev                                       # run it
cargo test --manifest-path src-tauri/Cargo.toml   # tests
npm run build                                     # installer in src-tauri/target/release/bundle
```

## License

MIT
