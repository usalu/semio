# Decision: a local file the replica does not recognise

**For you to decide.** It happens when the replica has no memory of a file (fresh machine, lost row, lost state), the file holds content the fleet has never seen, and another machine has published something else at that path.

**Example.** You edit `notes.md` this morning. The replica's state is lost. A colleague's version from yesterday is in the store.

## Option A: the store wins (today)

Your file is replaced by the colleague's. Your text is copied to `.cache/f/lost/` first.

- A machine set up from an old clone converges with no manual work.
- Your work vanishes from the tree. You find it only if you look at `status`, `conflicts` or `lost/`.

## Option B: hold and ask

Your text stays in place. Nothing is published or overwritten for this path until `repo replica conflicts --resolve <path> --keep-local` or `--take-theirs`.

- Nothing changes without a decision.
- A machine with much unknown content shows many held files, and resolving them one at a time is tedious.

## Advice: B

- On 21 and 22 December newer files on this Mac were replaced by older ones. Copies existed, but the work had to be searched for and restored.
- The usual stale machine stays automatic: content the fleet published earlier is recognised and brought forward. Only content nobody has seen is held.
- A wrong hold costs one command. A wrong replacement costs the search, if anyone notices.
- To go with it: resolving a whole folder at once, and a status line with the number of held files. Neither is built for this case.

## Why not "keep it only if it was saved after the head"

The two times come from different clocks: the file time from this machine (or from whatever tool set it), the head time from the publisher. A recent edit looks old, and is replaced, when

- this clock is behind the publisher's, or any clock in the fleet ran ahead and pushed the head time forward (existing rules allow 120 s, some allow nothing);
- the file kept an old time: `cp -p`, `rsync -t`, `unzip`, a copy in a file manager, a moved file.

The opposite also happens: `git checkout` stamps old content with the current time.

## What is true today

- The behaviour is A, in TypeScript and (by reading) Rust, and tests assert it (`case_j_t3`, `🧩️kept-clash` `t3`). B changes them.
- Since 22 December about 12:08 the code in the tree replaces nothing unless a synced, verified copy exists, in both implementations. If the copy cannot be written, the file stays, nothing is published and the path is retried. This does not depend on the decision. A daemon has this only after it is rebuilt.
- A version the fleet already published is still brought forward without a local copy or a message.
- `lost-restored/replica-status-replaced-line.patch` (not applied) adds "N local files were replaced in the last 24 hours" to `repo replica status`, in English and German. It is useful under A and harmless under B.
