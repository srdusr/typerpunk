# TyperPunk

TyperPunk is a typing game written in Rust. Practise on your own, race other
players, or try a code drill. The browser and terminal clients share the same
typing and scoring code.

[Play at typerpunk.com](https://typerpunk.com)

## What it does

- Word, timed, passage, and Zen modes.
- Live races with other players or bots.
- Code drills with syntax highlighting and short explanations.
- Practice based on the keys you mistype or hesitate on.
- Custom text from a paste, a file, or an Obsidian vault. Imported text stays on
  your device.
- Accounts, personal bests, friends, and a leaderboard on the hosted site.

## Run it locally

For the terminal client, install Rust and run:

```sh
cargo run --locked -p typerpunk-tui
```

For the browser client, install the [web build tools](web/README.md#requirements) and run:

```sh
./web/launch.sh
```

Open http://localhost:4173. Solo play works offline after the browser client
has built. Accounts, the leaderboard, and multiplayer need the API.

## Development

- [Project layout, local API, and tests](docs/development.md)
- [Text packs and the generated datasets](docs/text-packs.md)

## Licence

[MIT](LICENSE)
