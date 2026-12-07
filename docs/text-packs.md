# Text packs

The JSON files in `data/packs/` are the source. Cargo merges them during the
build, in filename order, and removes duplicate passages within each category.
The terminal client, API, and WebAssembly client all use the bundled result.

Edit the packs and rebuild the client or server to pick up changes. The
generated dataset lives in Cargo's build output.

## Passage fields

Each passage needs a `category` and single-line `content`. Add
`attribution` when there is a source to credit. Code passages can include
`language` for highlighting and `explanation` for a short description.

```json
{
  "category": "programming",
  "language": "rust",
  "content": "let letters = ['a', 'b', 'c'];",
  "explanation": "Create a fixed-size array of characters."
}
```

Supported highlighting languages are `javascript`, `python`, `rust`,
`clike`, and `shell`.

Players can submit passages from the Contribute screen. Approved entries are
served by the API and added to the bundled passages when the client loads. To
include approved entries from a local instance in the repository:

```sh
deno run --no-npm --no-remote --allow-net=localhost:8787 \
  --allow-env=TYPERPUNK_API --allow-write=data/packs \
  scripts/export_approved.ts http://localhost:8787
```
