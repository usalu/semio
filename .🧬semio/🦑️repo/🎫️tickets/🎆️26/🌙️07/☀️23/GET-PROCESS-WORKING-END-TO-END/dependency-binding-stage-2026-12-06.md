# Interrupted dependency binding stages

Canonical React source-cut overlay preflight stopped at two dangling, unreplicated symbolic links after the dependency store moved off the checkout.

| Source owner | Stage | Former target under `<checkout>/.cache/b/d/m` |
| --- | --- | --- |
| `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/📦️packages/🦀️rust` | `.65b1e73c0ed` | `j/7ae60501ce9bb099853f/w/219/node_modules` |
| `🧰️framework/🔨️modules/⏪️time-travel/📦️packages/🦀️rust` | `.371164c03d6` | `j/8339e70a58c593ba27cb/w/3/node_modules` |

Both source owners have physical `package.json` and `Cargo.toml` files. Each live `node_modules` symlink points at a different current generation in the machine-state store, at slots 219 and 3 respectively. The JavaScript dependency publisher derives the package endpoints from Bun workspace owner manifests and member `package.json` files. Its descriptor-relative publisher creates a dot followed by eleven hexadecimal digits beside `node_modules` for atomic publication. The existing `.gitignore` reserves this staging name locally. Abrupt termination can strand the link before publication or after exchange and before unlink.

With generated output links omitted, checkout capture now recognizes a stage only when the exact reserved name is a symlink beside a physical `package.json` and its literal absolute target names a root or member binding in the checkout-local or resolved machine dependency store. The old dependency target may be dangling. Windows junction spellings are converted through the framework filesystem path helper. Other entries still reach overlay preflight, which applies the authored-link escape check. Source custody, atomic exchange and failure cleanup are handled by their existing owners.

The JSON fixture recreates both concrete locations and targets, a relocated current binding, and negative controls for an authored link, an off-store link, a non-binding target, a noncanonical slot, a Cargo-only directory and a regular file. It compares the result to CPython pathlib and full regex matching. The overlay fixture captures a real source cut containing both a reserved stage and an authored link to the same external target, then checks the exact authored escape refusal.

The checkout snapshot and short overlay suites passed 14 tests and 97 assertions across six files on macOS, with fixture generations isolated from the host state and the ticket artifact path supplied. The older scoped-custody fixture needed a shorter temporary prefix to stay within the 160-character snapshot bound under a ticket. The existing overlay cleanup fixture now supplies the required source-cut flag. The touched source paths passed `git diff --check`. Windows and Linux execution were outside this host verification.
