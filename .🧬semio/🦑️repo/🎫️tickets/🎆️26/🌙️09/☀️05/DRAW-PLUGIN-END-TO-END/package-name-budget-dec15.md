# Package names under the 256 character cargo-output budget (Dec 15)

Failing case: `path-envelope/📐️budget` "every Cargo package fits the 256 character bound". Before: 4 outputs over (macos, component zone): tree-view 259 (prototype) / 257 (release), dwg associativity 257, xlsx physical-commit 257.

## Decision: shorten the package name, keep the folders

Cargo output paths contain the package name, never the folder. Package names in this tree are already free-form relative to folders (`dwg-sqlite-entities` lives in `entity-codecs`), and the folders are shared domain vocabulary (`associativity` is a module folder in four dwg trees, `artifact-tree` modules, the `editing::artifact_tree_view` re-export). Renaming folders would churn modules for no budget gain. Names now mirror the sibling convention (`-patch`, `-details`, `-objects-<topic>`).

| Old | New | Saved |
|---|---|---|
| `semio-s-artifact-stdio-contract-editing-artifact-tree-view` | `semio-s-artifact-stdio-contract-editing-tree-view` | 9 |
| `semio-s-artifact-stdio-dwg-snapshot-objects-associativity` | `semio-s-artifact-stdio-dwg-snapshot-objects-assoc` | 8 |
| `semio-s-artifact-stdio-xlsx-base-workbook-physical-commit` | `semio-s-artifact-stdio-xlsx-base-workbook-commit` | 9 |

`assoc` is the DWG term (`AcDbAssoc*`). `workbook-commit` equals its folder `🧳️workbook-commit`. Underscored crate identifiers renamed alike (`use` paths, 173 dwg references). The `editing::artifact_tree_view` alias and the project name `@semio-tech/stdio-artifact-contract-editing-tree-view-rs` (`📋️project.json`, `📋️build-owners.json`) follow the package.

## Changes (script: `package-name-budget-dec15.py`)

- Cargo.toml `name` and dependency entries (stdio contract, dwg workspace + 14 dwg crates, xlsx crates), Rust `use`/identifiers, `📋️build-owners.json`, `📋️project.json`, `📏️paths` fixture, `task-plan-real.json`.
- 100+ `Cargo.lock` files: renamed in place, the `[[package]]` block and every `dependencies` entry moved to their sorted position (no regeneration).
- Ticket notes/logs that contained the old names were rewritten by the same script (the ticket directory name contains an emoji, so the skip filter did not match); a few binary-ish logs under `ARTIFACT-SYSTEM-OVERHAUL-...` still carry old names, as historical output.

## Results

- `repo test-file .../📐️budget/🧪️tests/🟦️.ts`: before 0 passed 1 failed (cargo case, 4 offenders); after: PASSED (run 20261215T154515992Z-60322-2pba5o), no cargo offenders.
- `repo cargo ... check -p semio-s-artifact-stdio-dwg-snapshot-objects-assoc` (dwg workspace): exit 0.
- xlsx workspace `-p ...-xlsx-base-workbook-commit` check: exit 0; stdio workspace `-p ...-contract-editing-tree-view` check: exit 0 (each via `repo capacity run --memory=2500`; a 6000 MB ask starved the gate).
- Plain `cargo metadata --locked --offline` cannot validate locks here: registry crates are not in the offline cache and many locks are stale from other agents' crate additions (unrelated).
