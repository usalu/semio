# 🧩️ Contracts and adapters: open points (31 December, 15:00). Written, not compiled, not run

- **Shared cases:** fake 16 of 16. pi over real recordings 4 (`needs-sign-in`, `task-settles`, `tool-call`, `cancel`), `close` only over a hand-written tape: it proves nothing about the real pi. herdr over recordings 7 of 11; `not-submitted`, `interrupt-keeps-session`, `right-program`, `message-reaches-it` still need a recording, the exact exchanges are in the crate's `🗂️cases` fixture. A case without a recording shows as skipped.
- **A client CAN see one difference:** when a session ends by itself the fake says `done`, herdr `unknown`, because herdr gives no exit code. The test masks this. The sentence "nothing a client sees changes" is therefore not fully shown. To settle: the contract gets an explicit "ended, result not known", and the fake can play an implementation that does not know.
- **Fault, not mended:** after `interrupted` the projection drops the offers of a session and herdr never sends them again, so a client would lose its actions.
- To record: the four herdr cases, and pi's `close`, on the hub with scratch folders, once the hub is free.

## State 15:25: all three points above are mended or recorded, still nothing compiled
- "Ended, result not known" is a state of its own (`unreported`); the selection test no longer masks it. Offers survive an interrupt. All 11 herdr session cases and pi's `close` have real recordings; no case is skipped.
- **Found while recording (measured, 1 of 4 probe turns and once before):** herdr calls pi `idle` before pi has drawn its screen. A task sent then stays unsent in the input box while herdr answers success. The adapter now says `starting` until the screen is drawn and refuses a task as busy until then; with that wait 8 of 8 arrived.
- That test looks for pi's border line of 20 characters. If a new pi draws it otherwise, agents stay `starting`: harmless, but nobody can work. So a new pin of pi needs these recordings anew.
- Still open: typing without sending, or keys, while `starting` can be lost; a wrong program behind the right name is caught only with the real programs, not by the replay; Windows and a signed-out screen are not recorded.
