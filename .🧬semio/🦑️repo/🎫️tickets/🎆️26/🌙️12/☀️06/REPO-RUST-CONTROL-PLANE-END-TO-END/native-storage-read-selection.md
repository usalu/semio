# Shared Native Storage Selection for Graph and Cache Reads

The graph reader and the task-cache reader now use the same Rust storage backend selector. Its environment adapter uses the authored variable names and declared platform and capability lists. An empty environment override is absent, a non-Unicode setting is refused, all requirements must be met, and an unknown preference is refused. The selector keeps its previous ranking and declaration-order behavior.

The graph reader now maps the Rust Windows target to the declared `win32` directory backend. It compares the physical checkout's storage declaration to the embedded contract before selecting, without retaining a second in-memory copy of the declaration. Task cache keeps its existing declaration and Products custody checks. The public graph ingress still delegates its protected request forms, including the capability overrides it already excludes. Native file-report support and running Windows custody are outside this source change.

## Verification

- `20261217T070253130Z-83761-yjrs5g` reproduced seven baseline divergences. The graph reader refused the default Windows directory selection, ignored an unsatisfied quota and accepted an unknown preference. The task-cache reader refused the empty explicit override.
- `20261217T070521750Z-86015-ssteg2` compiled the actual shared selector and both selection seams under a 384 MB reservation. Rust and SQLite agreed on all 13 environment vectors. All four shared Rust tests passed, including the authored fixture with the existing independent Python oracle and refusal of non-Unicode settings.
- The same run type-checked the current physical Workspace observer for Windows GNU/LLVM and Linux musl. The Windows check emitted the existing unused-field warning in the Workspace copy module. Cross-compilation covers those source and API boundaries. A live NTFS attachment, mounted lease contention and a public Windows graph read still need native execution.
- Manifest and lock dependency resolution passed `20261217T070601171Z-86488-kwmgi6`. The scoped diff check passed `20261217T070601167Z-86487-3w215n`.

There was no new sealed graph, full Repo link, release install, or pointer movement in this verification. This changes the source-native selection path. The earlier installed graph refusal still requires a generation built with the current storage contract.

[Exact Rust and cross-target proof input](native-storage-read-selection-probe.py) · [Installed graph evidence](native-graph-serving-heads.md)
