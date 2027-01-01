# A plain Rust store is never moved (1 January 2027)
Stage `a-plain-compiler-store-is-never-moved-stage`, 8 files (sum of 07:16 in the message to fast-landings), laid by `lay-plain-store-stays-stage.py`.

**06:00:** lands by day, in one go with step 2 of the `repo run` cure; until then the way back keeps `repo run` closed. Tests not run yet, types running.

## What was wrong
`repo cargo` builds in a plain folder `.cache/b/r/m` on most Macs. Commands that want a disk image in this place (`repo run`, `affected`) took that content for a leftover. If nobody had written there for ten minutes, they renamed it to `r-stranded-<ms>` and began empty. Found so far: g1-m14, m17, m06, m03.

## What changes
| File | Change |
|---|---|
| `🔒️leases/🚚️moves/🟦️.ts` | The shared move guard knows the plain store (`plainCompilerStoreV1`: the folder of the partition `rust`, no `fixed.*`, no `plain.dir`, a file somewhere below `m`, same device) and answers "stays" before it asks anything else |
| `🔒️leases/🚚️moves/📖️texts/🔣️.json` | The sentence, English and German |
| `🏷️origin.json`, `🏷️origin.py` | an older test said the Rust store is set aside with a note; now it says it never is |
| four new files | tests: cases, Python oracle, the guard with three movers, the real opening step in a private repository |

All three movers that can meet this folder go through the guard: `imagelessMountSettledV1`, `quarantineNativeFixedStrayRootV1`, `retainFixedUnpublishedBirthV1`. The movers of the receiver shell and of torn receivers do too. By reading, not touched: `quarantineOrphanedCompilerStoreV1` renames without the guard, but works on the compiler child's own folder; the mesh's collector and the gate's emergency clearing are not commands that build.

## What it opens
Nothing. `repo run` goes no further on such a Mac: it stops with the sentence. `repo cargo` works as before. A disk image or a marked folder opens as before. Leftovers of other partitions still go aside.

## What it does not do
- `repo run` does not work on these Macs yet. That needs a partition opened as a plain folder, and a change in `🏠️machine-state/🟦️.ts`, which is among the shared command inputs of the Rust projects.
- Stores already moved are not brought back.

## Landing
Two steps, the text first: the program uses the new text. Back: both old files, in the opposite order.

## g1-m08 has an unsent text of the same file (looked at about 06:10)
`e7c773880852…`, secured in `~/.local/share/semio/own-texts-secured/g1-m08/`: one line differs from live, the question for users of the partition carries `relocating:true`. Both changes join without conflict (`diff3`, nothing run). The plain store is answered before that question is asked, so the two do not touch each other. Landing mine must not overwrite this line on g1-m08.
