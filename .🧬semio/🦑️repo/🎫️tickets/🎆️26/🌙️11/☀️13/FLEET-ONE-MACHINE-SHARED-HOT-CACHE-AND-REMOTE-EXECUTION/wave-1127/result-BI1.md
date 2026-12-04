ready to land: /Users/ueli/semio-wave-sp/1204/BI1/stage (queued `BI1 <stage> LP1b` right after LT1)

# BI1 (1204): typecheck baseline identity is file, code and line anchor, not message text

## Cause
`landTypecheckKeyV1` keyed a diagnostic by file, code and the normalized message. A stage that changes a type an error prints (an added field of an object type, a union that prints in another order) changes the message of an error the live tree already has, so it counted as new (LS1, batch B103226). Test reds were already judged by identity (U3f); the typecheck reds had the message weakness.

## Fix (`land/📒️baseline/🔬️typecheck/🟦️.ts`, schema)
- New `landTypecheckAnchorV1(source,line)`: the content of the error's line, whitespace collapsed, cut at 400 characters; `undefined` for an unreadable, blank or out-of-range line.
- Key = file, code, anchor. The message is detail only; it is the identity only when no anchor is known (then the old normalized message, so nothing gets weaker).
- `landTypecheckSplitV1` anchors the stage rows from the overlay file, `interpret` anchors the live rows from the live file; the anchor is stored with each live diagnostic (schema `Diagnostic.anchor`, optional, 1..400). Old stored rows without anchor stay valid and match by message until the 6 h verdict age ends.
- An error on a line the stage edited has another anchor, so it is the stage's. Every live diagnostic still excuses at most one row (multiset), so a second copy is new.
- Limit: a stage that fixes one error and creates another of the same code on the same unchanged line is not seen (same anchor, same code).

## Tests (`📒️baseline/🧪️tests/🔬️typecheck`, 16 pass)
- Language-agnostic table `🔣️.json`: 5 new anchor cases, 9 `programs` (live and stage source), 6 `anchor` cases; schema `ProgramCase`, `AnchorCase`.
- Third party: the TypeScript compiler runs on every program pair; verdicts from its real diagnostics must equal the table. The test also asserts which fixtures change the message and that the old message identity would be refused by them.
- Independent Python oracle (`🐍️.py`, `python3 -I`) derives anchors from the sources and judges the same compiler diagnostics.
- Fixtures: added field (message changes) = live-red; union order (message changes, same line) = live-red; insertion above (line shifts) = live-red; whitespace-only reformat = live-red; new error on an edited line = new; same code on an edited line = new; extra error of the same code on another line = new; copy of the live line = new; new error elsewhere = new.
- End to end through `landRunV1`: changed message lands, shifted line lands, edited line refused, additional error refused. Two existing end-to-end cases use `line:2` (an unedited line) because the stage edits line 3 of `lib/a.ts`.

## Proof (one overlay `~/.l/3f08/boot-BI1`, nice 15, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, one process at a time; deleted)
- baseline typecheck test 16 pass; baseline tests/retry/fill 29 pass; land `🧪️tests/🟦️.ts` 74 pass.
- tsc over the staged typecheck module, its test, gates, land command and baseline command: 0 errors in `🚉️land` files (the 18 remaining errors are in unrelated files, same as live).
- Not run: `repo land check`, remote worker lane (the worker returns the same rows, anchored locally from the overlay).
