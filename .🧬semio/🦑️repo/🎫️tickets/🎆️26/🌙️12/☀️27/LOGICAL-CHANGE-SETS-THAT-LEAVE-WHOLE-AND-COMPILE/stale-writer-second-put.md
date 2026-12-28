# A second put on a held stale put gets through (found 27 December, 12:00)

`🛰️remote-operation/🧬️schema/🔣️.json`, from the journals and `.cache/f/held-stale.jsonl` of the hub:

| Time | Machine | Base → content | Hub |
|---|---|---|---|
| 10:51:42 | hub (5a8) | 5456297b → e5ff9ba0 | head |
| 11:28:22 | g1-m15 | 5456297b → 623376ef | held, `stale-writer` |
| 11:41:52 | g1-m15 | 623376ef → 0498e034 | not in the hold list; on live at 11:50:38, `replica-behind` lost from `waiting.refused` |

`🔌️client/🟦️.ts` of the same author (e10d7cff → ede74e7b, 11:41:29) was a first put and was held.

Rule (`🎣️tiers/🦀️.rs`, `stale_writer_holds`): a put is held when its base is an older content in the ring of the path. A held content never enters the ring, so a put written on it has an unknown base, not an older one, and passes. The author's second save therefore undoes the protection. That the installed binary has this rule is inferred; its behaviour matches.

Repair (Rust and the TypeScript twin, not written yet): a put whose base is a held content of the same path is judged by the base of the held put, so the whole line of the author stays held until it contains the head. Test: the three rows above.
