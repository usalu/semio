# Writer Retained Lane Result

The mounted retained operation reserves a WindowTransient result page from the accepted store receipt. The page token contains the operation and generation, while its JSON payload contains only generationBefore and generationAfter as u64 numbers. The page does not itself contain the captured exact window identity or document generation. The browser turn router acknowledges ordinary pages and does not retain this payload.

A safe result must bind the page token to the admitted operation and captured window authority across asynchronous turns, reject duplicates or mismatches, and preserve u64 precision when decoding JSON. The resulting evidence must be correlated to an exact post-publication snapshot before it can establish selection; neither artifact revision nor a UI patch supplies that evidence. Simply exposing the page as a selection result would permit unrelated operations or window partitions to be conflated.

No production changes or tests were made in this investigation. Native builds and mounted browser acceptance remain unverified. Relevant sources are retained-command/🔄️full-operation/📃️mounted/🦀️.rs, retained-command/🔄️full-operation/📃️wire/🦀️.rs, and actor-reservation/📤️turn-effects/🟦️.ts.
