# Native `tools verify`: what moves into the tree

Correction to `bun-fallback-inventory.md`: a native `tools verify` already existed (`⌨️cli/🧭️repo-cli/🧰️tools/✅️verify/`). The default selection never reached it, so `repo tools verify` ran the whole TypeScript route:
- `openssh` (Windows only) has a version pattern the native parser rejected, and rows were parsed before the platform filter, so the default group failed on every host;
- the 8 assistant rows (`claude-*`, `codex-*`, `antigravity-*`, `cursor-*`) had no native placement.

This port changes that command; it adds no second list of tools.

Paths are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/`, here and in the tree. `base.sha256` holds the hash of each tree file the port was made from: check `shasum -a 256` before copying, and redo the change by hand where a hash differs.

Copy (replace): every file listed in `base.sha256` with a hash. Add: the files marked `new`.
Delete: `📚️library/🏗️build/🧰️tool-setup/📋️report/🧪️tests/namespace-selection.json`.
Manifest lines: none (no new crate, dependency or test target).

## Behaviour
- No capacity grant, no `prepare_workspace`, no runtime download: a missing runtime is reported.
- 4 probes at once, 15 s per child process; each finished row is printed to stderr as `n/total row`; the table on stdout stays in table order.
- Warden: it books for an ungranted heavy probe (`script`, `wasm-tool`, `cargo` kinds) but refuses, and so ends it, only after `unadmittedClaimSeconds` = 20 s. 15 s stays below it; a test holds that.
- Assistant rows run the registry's own hook script under the launcher's Bun.

## Output against TypeScript
Same rows and verdict. Differences: the last line reads `Runtime: native Repo` (as the native command already did), and a probe over 15 s is `failed` with an EN/DE timeout text, where TypeScript waits.

## Not checked
- Nothing is compiled; `rustfmt` only parsed the Rust files. The Python oracle passed its 9 outcome cases.
- The Rust outcome tests run on Unix only (`/bin/sh`).
- `tectonic` still goes through `prepare_print_custody`, which starts the Bun build front end and may write its storage. Under the 15 s limit it can report a timeout where TypeScript passes.
- `📚️library/🏗️build/🌡️host-capacity/🛂️admission` still lists `tools verify` for the TypeScript route, which stays as the fallback (`SEMIO_KILL_LEDGER`, unreadable registry).
