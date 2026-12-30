# Energy: two states of your work joined, and what I decided

30 December 2026, by "Fleet: change sets that compile before they leave".

At 22:30 on 29 December g1-m15 was reset to an older state. Your later work was set aside, not lost. From 01:20 on a Codex session on g1-m15 worked on that older state and sent it. This is both joined: what either side added stays.

## Decisions for you

| Question | What I did | The other way |
|---|---|---|
| Your mutation `configure-air-system` uses the verb `configure`, which our closed list of verbs did not allow | Added `configure` to the list and its schema | Rename the mutation, for example to `change-air-system-design`, and take the verb out again |
| Doors: the mutations are on live since 25 December, the model behind them (`Door`, `doors`) is in no text I hold | Left alone; nobody uses them, two crates stay red | Finish or remove them |
| `🧭️selection/↔️move` calls `Refusal::message`, which does not exist there | Left alone; nobody uses it, one crate stays red | Finish or remove it |

## Where both sides had changed the same place

| File | Taken |
|---|---|
| `🔀️file-transfer` | Your newer structure (a crate of its own), plus the new check from g1-m15: IDF and epJSON export also refuses when the model has air loops |
| `🖥️editor-impl`, `📄️natural-file` | Your newer structure; the line from g1-m15 was written for the file before the split |
| `🎛️air-system-design` | The new folder name from g1-m15 (before: `🌬️air-system-design`), followed in 6 files |
| Reference diff schema, one SQLite fixture | g1-m15's text |
| Test of the engine model, kernel test | The text from before the reset |

One file is left at the old place, `🌬️air-system-design/🛠️configure/✅️native-validation/🦀️.rs`. Nobody uses it any more; removing it is yours to decide.

## Mended without a decision

- `🧺️bulk/🧾️apply-batch`: two calls named in full, because the new code made them ambiguous.
- `📊️results/🔎️indexed`: a missing pair of brackets.
- `📈️chart` window kit: a one-line stand-in from 25 December had replaced the original from 24 December; the original is back.
- xlsx `set-worksheet-pane`: its descriptor and schema had not been sent along with the source; added from g1-m22.

## What has been checked

Four library checks on g1-m17. The last one, on the state of 01:45, checked 964 crates. **After the join nothing has been compiled yet:** the fifth check could not be sent, the hub's disk was too full. Tests of energy have not been run.
