# Sourcing Descriptor Drift, Dec 15

The retained prototype launch reported descriptor drift for sourcing and its three extensions. Its retained sourcing model is `.cache/b/p/m/c/e1e2a41dc5d89db431fd8c0686bd172bd271c22da24c0150742cebc4628a5af7/browser/prototype/component-models/cbf896c91e23510832f5791a/e0c939ac8d779ac686f7358d`.

A keyed structural comparison shows a substantive contract difference beyond positional changes: undo, redo, copy, cut and paste are editor actions in the committed descriptor and commands in the retained component; viewer copy likewise moves from actions to commands. The retained editor keybindings also add mod+y for redo. Many printed diffs compare shifted array indices and therefore overstate changes. Integer versus floating-point representation of numeric schema values is another serialization difference.

For beams, slabs and windows the retained and committed JSON values are structurally equal and descriptor packs are byte-identical; JSON bytes differ, explaining the blank drift text. This is not semantic evidence of a changed extension declaration.

The repository owner `readComponentSourceVerdictV1` checked each of the four retained models against the live checkout and returned stale, with one changed source: `🧰️framework/Cargo.toml` (recorded SHA-256 starts `02d7da3d`, live `9c90a38f`); no contract changes were reported. Therefore the retained outputs do not prove current live source, even though no other observed source changed. They were not copied or published.

The documented owner `repo run workspace:components -- describe sourcing --profile prototype` executes `describeComponentsV1`, which calls the warm component build driver with `describeMode: write`; it may reuse warm artifacts but is a selected build, not a pure re-emission from the retained model. No supported no-build route that revalidates the retained model against the live checkout and publishes its pair was found. A current-proven selected describe, or an owned no-build publication operation with equivalent provenance validation, is needed before updating the authored pair.
