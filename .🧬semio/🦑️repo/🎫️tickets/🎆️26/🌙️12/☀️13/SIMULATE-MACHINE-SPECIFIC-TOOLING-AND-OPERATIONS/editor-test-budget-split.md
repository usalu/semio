# Editor Test Budget Split

The editor host test target reports 3,930 / 4,000 active lines. Its manifest, typed media, and interaction-topology tests form a 128-line module exercising public editor APIs. The existing production-and-clipboard integration target can own that module directly; the staged edit changes only module declarations and explicit imports, without copying tests or changing Cargo metadata. This provides approximately 128 lines of host-test headroom; the repository source census must be rerun after landing to measure the exact result. The private command-surface tests remain in the host unit.

`stage-editor-test-budget.mjs` checks unique live anchors and runs pinned rustfmt syntax checks on both staged roots. No native typecheck or test has been run: the browser build is active and the change remains staged. Run the existing `process3d_production_and_clipboard` and editor unit targets after landing, and rerun `repo limits`.

The split was mounted with freshly checked anchors. `repo limits --json` reports the host test unit at 3,800 / 4,000 active lines (19 source files), down from 3,930. The integration target produces no near or over row; the command does not report its exact count below the warning threshold. No native compile was launched.
