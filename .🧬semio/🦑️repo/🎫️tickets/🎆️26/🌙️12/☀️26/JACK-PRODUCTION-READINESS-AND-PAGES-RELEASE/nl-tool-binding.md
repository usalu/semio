# nl tool-check compiler binding

The incomplete `nl` stage captures the live builder and its existing test, and changes the TypeScript require base from the target root package manifest to `import.meta.url`, the captured builder which declares the installed TypeScript edge. The target root continues to drive the dynamic authorizer imports, source views and resolution. A test constructs an alternate target root with its framework tree linked to the authored tree and checks the parser port.

No formal or captured-loader gate has run. The positive alternate-root test is authored but unvalidated; a linked tree is not evidence for a distinct checkout with differing implementation bytes. In particular, sealed loader authorization and this test must be exercised before landing. The stage must not be applied or combined until those checks pass. No global seal promotion or live source changes were made.

## Captured loader validation and frozen custody

The isolated harness `nl-sealed-probe.ts` uses the real compiler source capture, issued process envelope, content-backed derived snapshot, captured loader and owned child command. It adds a test entry to the captured builder and substitutes only the exact old or staged builder bytes in that snapshot; no live source is edited. Old owner run `20261229T144633762Z-15184-9c8pnf` failed with the reproduced undeclared `package.json → typescript` require. Staged owner run `20261229T144643755Z-17303-9ag6o8` passed `toolBuilderPortsV1` and parsed a star export with the captured `installed:typescript@5.9.3` edge. This is a targeted captured-loader test, not a full Repo land gate.

Independent mixed-source run `20261229T144723452Z-24015-tlnlh7` passed a target root whose framework directory linked to the live authored framework. The same linked target under the real captured loader failed in `20261229T144746158Z-27779-olwz2d` before compiler selection: its alternate absolute authorizer import was outside the captured image. This is an observed captured-loader scope restriction and does not prove a distinct checkout works. The authored stage test itself and full formal gate remain unrun.

Frozen stage manifest SHA-256: `0d0858f3568b58183d818f6e4dd9ba8a3b703453a779db21dd3d5cafb7f60c3c`. Builder postimage: `3bc9070fc980d33898c4c7c178fa68426fbac9e6d8ace4c410cde040b1453010`; test postimage: `3e127964c8fe85b4a006dd6589996bee340495f82d629d6266ba435308bd137c`. No apply or seal promotion was performed.
