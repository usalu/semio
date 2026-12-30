# Browser recovery member ownership

The browser's post-load verification used only top-level string properties. Actual archive members store their artifact, owner and slot identifiers in nested objects, so the prior check treated distinct members as identical. The verification now uses the declared archive wire types and compares both artifact references, the slot and the owner's child identifier. Changes to ordering or bytes do not change ownership.

Run 20261227T044425276Z-55741-sxnnl8 reproduced five false successes. All seven neutral cases passed in 20261227T044447679Z-57496-tipr18. An independent SQLite set difference confirmed the complete, missing, altered owner, altered standard, altered slot and duplicate cases.

The renderer also now sends inbound replacement archives to the actor's merge operation. The store worker already suppresses exact local echoes. The actor can identify work ahead of the stored archive and trigger a write. A prior incomplete shell-side filter would have bypassed that decision on repeated data, which can occur after reconnect or an external revert.
