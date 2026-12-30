# g1-m08's waiting packages: the four gates (29 December, 17:47 to 17:57)

All waiting packages laid together over live: 1,733 files that live does not have like that (1,091 new). Reading only; nothing compiled. The packages' own lists of deletions (`deletes.json`) are not part of this run.

## Take out, live is right

| File | Package | Why |
|---|---|---|
| `🏃️process/🔒️leases/🟦️.ts` | framework-process | Two people mended the same waiting at the same time. Live's text also names holders that are not registered; m08's lacks that and two functions a live test uses. |
| `📕️xlsx/…/🗣️vocabulary/sheet-id.rs` | plugins | Written 11 minutes after live's, without knowing it. Live's has functions two other live files use: a certain compile error with m08's. |
| `📏️layout/…/🧳️retained/🧪️tests.ts` | plugins | Only change: it names `./🔮️oracles/🟦️.ts`, which nobody has. Live's `./🔮️oracle.ts` exists. |

## Join anew

- `📚️library/🏗️build/🗄️cas/🌡️partition/🟦️.ts` (repo-library): live got `casRoleHolderV1` at 15:20, after the package was made; `🗄️cas/🚦️guard` uses it.
- `📸️snapshot/🧪️tests/🔗️linked-parent/🟦️.ts` and `📖️texts/🔣️.json`: `m08-bring-repo-library` and `snapshot-lane-safe` carry different texts. Whichever lands second is joined.

## Tests that are in, while the file they test is held back

Every missing name stands in m08's held text of the target. These tests must wait for, or land with, that file.

| Held file | Package | Names |
|---|---|---|
| `🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts` | os-renderer | `naturalFilePagedMaximumV1`, `usePagedNaturalFileV1` |
| `🔝️Navbar/🟦️.tsx` | framework-ui | `navbarFittedWidthV1` |
| `🖱️ui/🧬️contract/🧩️component/🟦️.ts` | framework-ui | `uiNumberLocalText`, `uiNumberLocalTyped` |
| `🌡️host-capacity/🎫️gate/🟦️.ts` | framework-process | `declareHostCapacityReturningV1`, `readHostCapacityLentMegabytesV1` |
| `🌡️host-capacity/🛡️warden/🟦️.ts`, `🔁️loop/🟦️.ts` | framework-process | 4 names |
| `🗃️unit-cache/🧵️lane/🟦️.ts`, `🏊️pool/📍️placement/🟦️.ts`, `⏳️admit/🟦️.ts` | repo-library | 5 names |
| `🗄️cas/🗜️packed/🟦️.ts` | repo-library | `packCasBytesSyncV1` |
| `🌐️remote-execution/🚀️offload/📐️policy/🟦️.ts`, `🚦️admission/🟦️.ts` | repo-library | 7 names |
| `🌐️vite/📥️inputs/🟦️.ts` | repo-library | 2 names |
| `🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs` | repo-library | `projectedProviderLibraryRootV1` |
| `🔬️typecheck/🧠️heap/🟦️.ts` | repo-library | `typecheckCompilerOptionsV1` |
| `📕️xlsx/…/🪟️sheet-pane/🧬️schema/🔣️.json` | plugins | the schema file itself |

## Looked at, no fault of the packages

- Types of `.mjs` files (`PartitionPortsV1`, `TakenMemoV1`, `PackedRowListV1` …): they stand in the `.d.mts` beside it.
- `obj_leaf`, `ply_leaf`, `stl_leaf`, `gltf_leaf`: local aliases with the same name in two plugins.
- `🌎️hub/🧪️tests/🕹️gis-map-process`: names `validateAndPublishTrustedStdioGisCandidate`, which its target does not export. Live's test has the same fault already.
- `📑️tender/worker.js`, `pdf-renderer.js`: named at run time; probably built files, not proven.
- Names such as `ü.txt`, `main.rs`, `a.ts` in tests: made by the test itself.
