# TyperPunk

**A typing game for the browser and terminal.**

Practise with quotes, code, or your own notes. Run a quick WPM test, work on
the keys you keep missing, or open a multiplayer room and invite a friend.

[**Play TyperPunk**](https://typerpunk.com) · [Run it locally](#run-it-locally) · [Add a text pack](#add-a-text-pack)

![A TyperPunk custom text session with a partly typed passage and live speed and accuracy](docs/images/custom-text.png)

## Pick a mode

| Mode | How it works |
| --- | --- |
| **Words and Timed** | Set a word count or a time limit. See your speed and accuracy as you type and review the graph at the end. |
| **Passages and code** | Pick a pack such as Literature or Programming. Code drills show syntax highlighting and can include an explanation. |
| **Practice** | Build a drill around the keys you mistype or hesitate on. |
| **Zen** | Type at your own pace and finish whenever you like. |
| **Multiplayer** | Find a race or share a room code with friends. The hosted game also has personal bests and a leaderboard. |

### Make it yours

- **Rules** lets you change the length, word-list difficulty, punctuation, and
  numbers for generated text. Use the language picker to switch vocabularies.
- Pick a theme and switch keystroke sounds, the blinking caret, or live stats
  on and off.
- Try **Blind Mode** to hide mistakes until the results screen, or turn on
  **Suggestions** for a hint about the next character.

## Bring your own text

Choose **Single Player → Custom** in the browser.

- **Paste or choose a file.** Load plain text, Markdown, code, or subtitles.
  Select **Use this text**, then pick **Custom** again to start.
- **Open a vault.** Select **Choose vault** and pick a note from an Obsidian
  vault or Markdown folder.

Long documents are split into segments and the browser remembers where you
left off. The files stay on your device.

### Add a text pack

Use a pack when you want your passages to appear in the mode picker after
building the game. For example, create `data/packs/field-notes.json`:

```json
[
  {
    "category": "field notes",
    "content": "At the end of the trail, a wooden bridge crosses the river."
  },
  {
    "category": "field notes",
    "content": "Stop in the middle and listen for the water running over the stones."
  }
]
```

Run `./web/launch.sh` again and choose **Field notes** in the browser. Each entry
is one passage. See the [text pack guide](docs/text-packs.md) for attribution,
syntax highlighting, and community submissions.

## Run it locally

### Terminal

With Rust installed, run this from the checkout:

```sh
cargo run --locked --release -p typerpunk-tui
```

### Browser

Install the [web build tools](web/README.md#requirements), then run:

```sh
./web/launch.sh
```

Open `http://localhost:4173`. Solo modes work offline once built. Accounts,
the leaderboard, and multiplayer use the API.

## How the project fits together

The terminal and browser share a Rust typing engine. The browser runs the
engine through WebAssembly, with a TypeScript interface built on browser APIs.
The API handles accounts and multiplayer and uses PostgreSQL.

- [Repository layout, local API, and tests](docs/development.md)
- [Web build requirements](web/README.md)
- [Text pack format](docs/text-packs.md)

## Licence

[MIT](LICENSE)
