# Group membership during source changes

Browser WGPU now obtains a fresh Store group catalogue before publishing an unscoped tag operation whenever Store discovery has already established authority. This includes operations that staged only bundled plugins. Shell verifies the base roster with the Worker, accepts the matching group metadata and compares the resulting selected IDs with the original tag selection. A newly discovered member of the selected tag refuses publication. Changes to other tags leave a local-only operation eligible. Staged Store candidates still require exact captured catalogue and manifest metadata. A Hub-scoped operation continues to use its own admission authority.

React now tracks source withdrawal by plugin ID. An unrelated withdrawal can settle alongside a pending reload. A withdrawn selected or required candidate refuses its staged generation, and a delayed source response cannot reintroduce a withdrawn owner into discovery while the source still reports it. The withdrawal affects admission and discovery immediately. Existing resident lifetime continues to follow the host's retirement policy.

## Verification

- The Browser WGPU detached roster protocol assertion failed before the change, then passed with six portable roster cases. Receipt `20261227T121616045Z-33123-v4tv62`.
- Seven Graphlib and semver cases passed. Tree-sitter parsed the changed Rust Shell and four adjacent Rust sources and checked publication ordering. Receipt `20261227T121616008Z-33122-cjt2tq`. Managed Rust compilation still waits for memory admission.
- The [emitted Worker Chromium proof](wgpu-group-projection-browser.md) used the real Store group producer and confirmed refusal of a stale staged group after another browser page advanced the Store roster, followed by a fresh independent commit. The fixture used a page relay and loopback route and did not mount the compiled Shell.
- The React withdrawal regression failed before the change. The production hook passed the six portable announcement cases, checked against SQLite, including selected, required and unrelated changes while listing was held. Receipt `20261227T121835782Z-47340-tw273r`.
- Chromium held actual React descriptor fetches across both kinds of source withdrawal. The independent spreadsheet reload reached the activation registry at its new generation. Withdrawing the spreadsheet itself refused the next staged generation and preserved the preceding resident. The page retained its document text and performed zero navigations. Receipt `20261227T121835855Z-47339-e9gngf`.

The managed native and Wasm checks, release descriptor publication, and full mounted Play and Hub verification remain queued. This turn's source and browser proofs do not establish those release results.
