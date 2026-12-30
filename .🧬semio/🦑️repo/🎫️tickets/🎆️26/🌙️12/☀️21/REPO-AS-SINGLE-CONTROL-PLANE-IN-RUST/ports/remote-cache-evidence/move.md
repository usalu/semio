# Native `remote-cache evidence list`: what moves into the tree

Paths are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/`. `base.sha256` holds the hash of each tree file the port was made from.

Either apply `changes.patch` from the repository root (`git apply -p1`, includes the root `Cargo.toml`), or copy the files listed in `base.sha256` (replace those with a hash, add those marked `new`) and add the manifest line below.

Manifest lines:
- root `Cargo.toml`, members: `"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🧾️evidence/📦️packages/🦀️rust",`
- `⌨️cli/📦️packages/🦀️rust/Cargo.toml`: in the copied file.
- `Cargo.lock` gets one new workspace package and no outside dependency.

Delete: nothing. The TypeScript command stays, it is the fallback.

## Behaviour
- Native answers `evidence` / `evidence list`, with `--language en|de` or without.
- It asks the cache named by the local copy of the fleet facts. No copy, no cache, no answer, a status other than 200 or a body that is not a closed `EvidenceList`: the TypeScript command runs, which refreshes the facts and reports faults in both languages.
- After 1 s one notice a second on stderr (new text `evidence.progress`, EN/DE). Cancel: exit 130, no fallback.
- `show` stays TypeScript (Brotli decoding and diff).
- `📊️status/🦀️.rs` gains `definition_validator`, used by its own validator too.

## Output against TypeScript
The same document; only server data is printed. When the server never answers, the native attempt (30 s limit) is followed by the TypeScript one.

## Checked and not checked
- `rustfmt` parsed every Rust file from stdin. Nothing is compiled.
- The 7 answer cases in `🧪️tests/🔣️cases.json` pass against the TypeScript command; the argument rows only run in Rust.
- Not run: the Rust tests, the CLI route, a real signed request. The new TypeScript test may need listing wherever remote-cache tests are registered.
