# Flow tidy module repair

The three NodeGraph callers imported an absent `🧹️flow-tidy/🟦️.ts`; no committed history was found at that path. Restored `tidyFlowSelection` by reusing the existing `nodeGraphEditRows` journal parser and `issueFlowGestureStep` event-task helper. Each completed tidy event dispatches its nonempty operations to the graph action sink and refreshes the graph and overlays. Replies from a replaced session are ignored, and consecutive events do not cancel one another.

Extended the existing view-tools test with empty and malformed journals, session replacement, and consecutive tidy events. The original fixture checks row filtering and dispatch. The focused `repo test-file` captured the tree before the fix and failed on the missing import, establishing the red baseline. With the new module, `repo tools exec --light vitest -- run --pool threads --config flow-tidy.vitest.ts` passed all 9 tests (run 20270101T050804012Z-67835-rc9rg7).
