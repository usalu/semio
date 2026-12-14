# Terrain Completion Diagnostic

The opt-in --diagnose-picker Vite response instrumentation observes outcome frame variants and identifiers after decode, and the channel adapter completion, with only history and UI-scope presence. It keeps a bounded 128-event ring, prints it after a successful import and includes it in the existing timeout report. --nodata --diagnose-picker provides a small successful comparison. No payloads or raster contents are logged.

The command reply is not the final typed result: the outcome pump routes OperationCompleted separately and the shell applies its history patch. The trace distinguishes absent guest completion from absent adapter publication; it does not by itself prove why either is absent.

Red focused run 20261212T122552780Z-66479-i8c5wy; green 20261212T122639966Z-67361-ce1r0g (8 tests), diagnostics regression 20261212T122703605Z-67849-vvkiq1 (3 tests); Bun-transformed authored-source anchors matched in 20261212T122647389Z-67521-v1fwva. No browser or build was launched. Vite live response matching remains to be verified on the owned runtime.

## Exact Chunk Replies and Size Controls

Chrome run `20261212T163721999Z-21067-p0h031` confirmed the first trace attaches to live Vite modules. The 142-byte NoData file committed one import and passed Undo and Redo. The 65,536-byte input returned from both chunk commands and timed out before the history recorded the file action. The trace then lacked a chunk-to-frame association and converted bigint completion identifiers to null.

The next diagnostic captures each chunk’s decoded reply kinds, numeric request sequence and bounded output shape. It records validated operation and generation identifiers and preserves bigint completion identifiers as decimal strings. The `--nodata --pad-bytes=32769` control carries the same small raster across two chunks, using trailing spaces to reach the requested size. The focused run `20261212T165156893Z-12954-6tjyfy` passed 11 tests. Run `20261212T170009428Z-68577-ifgkgu` matched both transformed source anchors on the live tree and the held f7d934962919 cut. Physical verification of this second trace is pending.
