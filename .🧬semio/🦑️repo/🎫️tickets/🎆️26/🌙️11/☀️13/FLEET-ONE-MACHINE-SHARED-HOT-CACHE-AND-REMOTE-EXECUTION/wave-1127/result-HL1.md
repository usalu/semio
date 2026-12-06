ready to land: HL1 (3 files, no `after`; queued, precheck prints `HL1 OK`). It only makes the authorizer's refusal name the file. The creator of the hard links is NOT found, and 53,928 live Rust sources are hard-linked right now (see 1).

# HL1 (12/05): live source hard links, root cause search, relief

## 1. What I found (read-only)
- The 4350-byte `🧾️store-receipt/🧬️schema/🔣️.json` now has 1 link (new inode, rewritten 08:10:17 by the coordinator). No second path exists in `~/.l`, `~/.l-H403`, `cas/l`, `semio-wave-sp`, `.cache/{b,f,scratch,...}`, `.🧬semio`, `/private/tmp`, `~/.cache`, `~/.cargo`, `~/Desktop`, `~/Downloads`, `~/tmp`, `~/q` (inum searches). Old inode unknown, so it cannot be searched.
- NEW, live right now: **53,928 files under `🧰️framework` and `✏️s` have nlink 2.** Only `.rs` (48,837), `.toml` (4,800) and `.lock` (291). `ctime` climbs 08:13:22 to 08:20:26 in directory order (one walker, 7 min). That began after the coordinator restarted the gc at 08:10. Largest: `✏️s/🔌️plugins/📕️norm…` 12,997, `🗄️stdio` 10,166, `🧰️framework/🛍️products/💻️os` 6,235. Still nlink 2 at 09:10. The link partner is in none of the roots above, and not in `🧰️framework`, `✏️s`, `.cache`, `dist`, `native`, `holder`, `fl`, `staged`, `.cargo`.
- Effect: `repo cache cas status` dies with `Internal error: Authorizer requires bounded original regular source (reference 5ea834b7)`. The authorizer (`🔏️authorizers/🟦️.ts:84`) refuses any source with nlink != 1 and its error named no file. Cargo-side authorizer reads of those `.rs` files hit the same refusal.
- Ruled out by reading the code (none creates a link to a live source): `cas adopt` (places are only `.cache/...` and the bazel cas dir, and the 64 KiB `minBytes` is above the 4350-byte file); `cas.link` (reflink or copy); the land overlay (`cp -cR`, `COPYFILE_FICLONE`, symlinks); the read-oracle mirror (clone); `stage-run/change-sync` (clone); the revision `materializeRevisionV1` (clone or copy); the `.cache/f/code` and `.cache/b/r/m/u/sealed` snapshots (copies, nlink 1); keeper links (CAS objects only, `v1/k` empty). The only `link()` users left are locks, backups and unit-cache name links (CAS or build outputs). Precedent: 12/04 19:40 H94 `tree2` hard-linked 8,765 live files (a lane scratch tree). The same kind of lane tool (a `cp -al`/`ln` of the Rust sources) is the likeliest source; I could not see its process.

## 2. Fix staged (HL1)
- `🔏️authorizers/🟦️.ts`: the refusal now comes from `filesystemShapeErrorV1` (the shared helper `📥️inputs/🔏️revision` already uses), so the message and `error.path` name the file. It reads `... source: <abs path>`, and the class is a path to repair, not an anonymous internal error.
- Test `🧪️tests/🔗️linked-source` (`🟦️.ts` + `🐍️.py`): Python (`os.link`, `os.stat`) makes the file and the alias and reports `st_nlink` 2; the reader must refuse and name the path; after Python unlinks the alias (`st_nlink` 1) the same file reads with Python's sha256.
- Red before: `Expected to contain: <path>`, `Received: "Authorizer requires bounded original regular source"`. Green after: 1 pass; with the existing ancestry test, 10 pass 0 fail, direct bun `--timeout 120000`, pinned python 3.14.4, nice 15, transpiler cache off. Stage-restricted tsc: 0 errors in both files (7 authorizer files in the program).
- Not done, and why: making the reader tolerate links is refused by design (`filesystemShapeErrorV1` documents "more than one link stays an error"), and a typed code would diverge from that closed table. The command line `repo cache cas gc` fails at import time of the revision reader, so it has no per-file fallback; the only safe answer is no alias on live sources. Prevention needs the creator found: see 4.

## 3. Relief
- Is `repo cache cas gc --unreferenced` safe after the schema link was broken? Yes: the coordinator's run (pids 23259/23538, since 08:10) is past the import and runs lockless; it does not read the 53,928 Rust sources. Its speed is the problem: load 80, old two-pass collector (FS1 not landed): free 9.9 GiB at 08:13, 10.0 GiB at 09:11, so it has not freed anything material in an hour. Let it run; FS1 turns it into shard-by-shard eviction.
- Breaking the 53,928 links on live (a live edit, coordinator only; same bytes, atomic per file, mtime kept). Regenerate the list first, since it may have grown:

      cd /Users/ueli/Documents/semio && find 🧰️framework ✏️s -xdev \( -name node_modules -o -name target \) -prune -o -type f -links +1 -print > /private/tmp/hl1-links.txt
      wc -l /private/tmp/hl1-links.txt
      while IFS= read -r f; do t="$f.hl1-$$"; cp -cp "$f" "$t" && cmp -s "$f" "$t" && mv "$t" "$f" || rm -f "$t"; done < /private/tmp/hl1-links.txt
      find 🧰️framework ✏️s -xdev \( -name node_modules -o -name target \) -prune -o -type f -links +1 -print | wc -l     # must print 0

  Preferred: first find and remove the alias holder (nothing to edit on live), then re-count. If a lane process is still running that tool, stop that lane before the loop, or the links come back.
- Reclaimable on the CAS volume (83 GiB, 73 used, 9.9 free; read-only `du`, `repo cache status` cannot run until the links are gone):
  - `v1/o` 60.5 GiB (FS1 dry run 12/05 06:10: 99,334 objects, 49.8 GB unpinned, unlinked, old).
  - `cas/l` 10.1 GiB: two stale land overlays `l/3f08/s/main` (5.2 GiB, 11/30 14:50) and `l/e0d1/s/main` (4.9 GiB, 11/30 15:47), no process holds them; removing them frees 10.1 GiB at once (coordinator decision, not done here).
  - `v1/x` 1.1 GiB (expired lease lines of dead writers), `v1/t` 0.3 GiB, `remote-cache` and `unit-spools` 0.
  - Target: the store wants 16 GiB free; the stale overlays alone give about 20 GiB free.

## 4. Next
- Find the walker: whoever ran something between 08:13 and 08:20 that links `*.rs|*.toml|*.lock` of `🧰️framework` and `✏️s` (a Rust workspace copy with `cp -al`, `rsync --link-dest`, or `ln`). `lsof`/`fs_usage` on a still-running one is the fastest. Candidates by timing: the cargo checks of the stage lanes (`F3`, `RS50`, `FX16`, `GT1`) and the `st-FX17-0b2c62` chain overlay (built 08:13-08:21; its files are clones, nlink 1, so not it).
- Lane rule, already in the 00:40 and 03:30 addenda: overlays are `cp -cR` only, never `cp -l`/`cp -al`/`ln` of a live file.

## 5. Stage
HL1 at `/Users/ueli/semio-wave-sp/1205/HL1/a` (3 files, no `after`, title 187 chars). Overlay `~/.l/3f08/boot-HL1` deleted, no APFS mount, live untouched (live authorizer sha c99b5f52… unchanged); no live file edited by me.
