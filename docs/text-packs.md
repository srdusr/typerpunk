# Text packs

Edit passages in `data/packs/*.json` and regenerate the two bundled files from
the repository root:

```sh
node scripts/merge_packs.js
```

| Generated file | Used by |
| --- | --- |
| `texts.json` | The shared Rust core embeds it at compile time. The API reads it by default for race passages. |
| `web/src/data/texts.json` | The browser fetches it from the static web directory. |

The generated files are checked in so Rust builds can embed the passages
without running Node.js and the browser can load them from its own directory.
Commit regenerated files with changes to the source packs. CI checks that
both copies match the output of the merge script.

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
node scripts/export_approved.js http://localhost:8787
node scripts/merge_packs.js
```
