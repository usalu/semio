# Puzzle 2D boundary follow-up

Text-inverse delegates recorder to `semio-s-artifact-puzzle-2d-recorder` and board format import to `semio-s-artifact-puzzle-2d-board-import`. Recorder consumes the existing mutation, records, schema and editor snapshot owners. Board import consumes the existing snapshot and records owners. The aggregate explicitly reexports both; neither new manifest names text-inverse. Their Cargo dependency paths resolve locally.

The schema fixture and Bun/SQLite comparison passed in run 20261229T183428252Z-51208-n9763j: text-inverse 252,364 bytes / 21 files / 3,313 active lines; recorder 34,087 / 3 / 611; board import 24,548 / 7 / 496. Each resolves to the 262,144 / 32 / 4,000 default. Managed lock, Cargo compilation and behavior tests remain pending.

The separate 2D mutation owner remains 433,707 bytes / 35 files / 5,713 lines at baseline. Its retained preparation root implements the external `RetainedMutation<Puzzle2dSnapshot>` trait for the locally defined `Puzzle2dMutation` enum and its child preparation modules match that enum. Moving the enum or the retained root alone would make this implementation orphaned or introduce a cycle. The existing literal-id-inverse owner also depends on the aggregate. A real lower preparation interface or a coordinated relocation of the enum, retained implementation, leaves and codecs is required; no mutation aggregate source was modified in this pass.

## Retained row algebra staging

The typed node, edge and region diff-row construction, bounded allocation sizes, and cold input invariants now belong to `semio-s-artifact-puzzle-2d-row-algebra`. Its callback for setting a row id is generic over the ignored operation input, so it does not depend on the mutation enum; the retained trait implementation stays beside the enum. The new owner resolves to 6,197 bytes / 1 file / 93 active lines and passed the fixture plus Bun/SQLite comparison in run 20261229T183821159Z-2879-dks9gv. The original owner remains rejected at 428,739 bytes / 35 files / 5,635 lines, so this is a staged change, not completion.

The next candidate is the literal-id inverse cursor and its cancellation machinery (46,893 active bytes together): it hardcodes the mutation enum in its held payload and inverse list despite the source operation already being generic. A lower owner parameterized by output mutation type would retain the concrete inverse-payload implementations beside the enum. Its trait bounds, paid retirement and callers need coordinated migration and Rust law tests. Locks and Rust tests have not run.

## Literal inverse authority

Adopted pre-existing, previously unmounted peer code at `🏷️literal-id-inverse/⚙️core`: the core is generic over the output owner and retains the original funded cursor and cancellation machinery. The concrete enum owner supplies `Puzzle2dMutation` as the output type and implements the parameterized authority for CreateNode and ConnectHandles; the concrete enum and its external retained trait implementation remain together. The original and generic cursor/cancellation source retain the same diagnostic string sets. Manifest paths resolve, and no Cargo lock was changed here.

The schema fixture and Bun/SQLite test (run 20261229T184652841Z-92154-c01aw7) admit core at 51,165 bytes / 2 files / 486 active lines. The aggregate scan (run 20261229T184641253Z-89947-7z7u12) remains rejected at 378,544 bytes / 34 files / 5,162 lines; other coordinated extractions are needed. Rust compile, paid-retirement behavioral laws, and cancellation tests remain pending.
