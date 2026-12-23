# Old git pack `pack-7f7b76c2…`: audit and removal design (2026-12-23)

Preparation only. Nothing in `.git` was changed, nothing was deleted, `.git/semio-packs.json` was not touched.

## What is known

- Hub `.git/objects/pack`: of `pack-7f7b76c2803376f22e95ea365bbe1bd75cb994ac` only the `.keep` is left. `pack-f7b792638a39c3ae46011c414ad24cb603c06eb9.pack` is 9,189,417,490 bytes with `.idx`, `.rev`, `.keep`.
- No declared fleet operation reads `.git`, and `.git` is refused over the mesh.

## Audit: collect class `git-pack-audit`

Stage `~/.local/share/semio/disk-stage/git-pack-audit` (not landed).

`repo fleet collect <workers> --what=git-pack-audit` (never part of a default collect; reads only; same answer with or without `--dry-run`). One row per pack name found in `.git/objects/pack`:

`<name>  <size of .pack>  idx <ok|absent|unreadable|foreign>, trailer <ok|wrong|absent>, missing <n>/<objects>, open <holders>`

| question | answered by |
|---|---|
| (a) `pack-f7b79263` complete | size 9,189,417,490, `trailer ok` (last 20 bytes equal the name), `idx ok` (the index records the same checksum) |
| (b) every old object held elsewhere on that machine | `missing 0/<n>` in the row of the old pack; counted against the other packs of that machine whose index and trailer are ok |
| (c) nothing has it open | `open 0` (`lsof` on the `.pack`; `?` when it cannot be asked) |

Limits: the trailer is read, the 9 GB are not re-hashed (`git fsck` / `git verify-pack` in the removal does that). Loose objects are not counted, so `missing` errs on the side of keeping. A worker answers only once it runs the code; before that it refuses the class as unknown. An old pack without its `.idx` shows `missing ?` and must not be removed on that answer.

## Removal (design only, not built)

A second declared operation, one machine per request, never a default:

1. Run the audit on the machine. Continue only if old pack: `missing 0`, `open 0`; new pack: `idx ok`, `trailer ok`, expected size.
2. `git fsck --connectivity-only` (read-only). Record exit code and output. Stop if it fails.
3. Audit must not say `RETIRE AUTHORISED`. Then move every file of the stem `pack-7f7b76c2…` (`.pack .idx .rev .keep`, …) to `.git/pack-aside/<date>/` (outside `objects/pack`, same volume, so it is a rename). If a `multi-pack-index` names the pack, move it too; git works without it.
4. `git fsck --connectivity-only` again. If it fails or differs: move the files back at once.
5. Wait one day. Audit again, and check that the files did not reappear in `objects/pack`.
6. Delete `.git/pack-aside/<date>/` in a separate, confirmed request. Only this step frees the space; it cannot be undone.

Put back at any time before step 6: move the files back into `objects/pack`.

No `authorisePacksV1`, nothing in `semio-packs.json`.

## Replication: settled by a two-replica test (2026-12-23)

Two replicas of the sealed native binary (`be2ef157…`) on a scratch store and scratch repositories: an author and a worker, the old pack also covered by a newer pack. The real store and trees were not used.

| step on the worker | old pack on the worker | deletes published | author's pack |
|---|---|---|---|
| moved to `.git/pack-aside/`, healthy repository, 2 min | stays away | none | kept |
| daemons restarted | stays away | none | kept |
| `repo replica join` again | stays away | none | kept |
| stem listed under `retire` in `.git/semio-packs.json` (timestamp years old) | removed | 3 (`.pack`, `.idx`, `.rev`) | **removed** |
| repository that git cannot read (`tip-missing`, `index-missing`) | **written back within seconds** | none | kept |

- Nothing below `.git/pack-aside/` was published or copied to the other replica.
- So no new packgate rule is needed, and "one machine first" holds, under two conditions: the worker does not authorise the stem (a `retire` entry never expires when read), and its repository stays readable (any git repair on the worker brings the pack back, harmlessly).
- Audit and precondition: the audit now prefixes `RETIRE AUTHORISED;` to a pack whose stem that machine would publish. Do not move anything there.
- Watch during the day aside: files reappearing in `objects/pack`, and `repaired` lines in the replica log.
- Not tested: a receive-only resync after a register gap or a retired origin (expected to write the pack back), and moving the pack aside on the machine that authored it (the daemon can retire an own pack without authorisation; the hub has no old pack).
- The hub's published `.keep` delete came from a retire authorisation that existed for nine minutes, not from a way around the gate.
