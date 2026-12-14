# Coordinator Convergence Check

## Current replica

The workstation is `g1-m07`. The coordinator's earlier notice lists it among the old-stage workers. At 01:57 UTC, the fleet's last readiness record for this origin was 9.1 hours old and classified the worker as offline in `repo-mcp` backoff. The local replica status returned `daemon.running=false`. Its last convergence entry is from the prior recovery window, and the health record for old PID 83515 shows blocked trust after a timed-out store call. PID 83515 is absent. The supervised LaunchAgent still reports status 1. The current temporary lock belongs to this task's read-only `repo replica verify --json` process, PID 37453, which is not the supervised daemon. No external handoff newer than the user's coordinator update was visible in the connected local Codex threads or the shared ticket paths searched.

## Recovery copies

Before any synchronizing operation, I created and retained two immutable local repository-managed snapshots. The scoped source snapshot includes the live Hub, GIS plugin and development variants, related framework process, repository and retained-font code, and root Cargo configuration. It contains 19,447 files and has digest `c0decef6bd81c8f01e4f896e930315152dac94f1bf49cac9950d179bda341491`. Its root is `/Users/ueli/.lv/o/3f08/c/c0decef6bd81`. The GIS ticket snapshot contains 627 eligible notes and scripts with digest `b51a953ebc821e89f1e11b30d34066117a723aa2d2563b2da5fb19b44f149748` at `/Users/ueli/.lv/o/8e32/c/b51a953ebc82`. A normal live source snapshot already protects exact signed source `6c1ba242b79501a8a4ce08a25b8b6d7f2a228a073646500d3624f34e18bc1af7`. The recovery captures changed no shared source and used no Git worktree. Preservation is scoped to the GIS work and its related infrastructure and evidence; unrelated local modifications were not established because the broad Git inventory exceeded its bounded query time.

## Convergence status

The replica verification and compact status queries are in flight. Previous evidence includes a malformed active segment from writer `g1-m17` and a catch-up backlog. Conflict history is still present. No automatic conflict acknowledgement, store edits, daemon takeover, or blind join was performed. The signed GIS Hub and native Terrain retry remain active through local tools.

## Store and worktree findings

The read-only verify completed with exit 1. It checked 949,759 entries and counted 19,489 differences. The capped returned sample has 861 rows, of which 858 are under `.git`; 810 of those are content differences with expected hashes, including `.git/index`. This sample is dominated by Git records and does not establish a total for source conflicts. The current native policy deliberately shares selected Git paths, and its adoption implementation has a fleet-wins branch that can replace local `HEAD`, `packed-refs`, or refs. That behavior conflicts with this session’s requirement that `.git` stay local, so no adoption or daemon restart can safely be applied from this evidence. The adoption preview uses `--dry-run` only.

The shared store is reading again and `g1-server` published a head at 02:06:30 UTC, while `g1-m07`’s last upstream head remains 14:53:33 UTC on December 10. The previously reported malformed line in `g1-m17` segment 41 still fails JSON parsing at byte 514,533 in a stable read. The worker has since opened segment 42; that does not make the older line parseable. No journal record, conflict object, or Git file was modified.

The read-only Git inventory with optional locking disabled completed with 967 paths relative to its local baseline. I acquired additional immutable recovery copies of the live changed paths, separating repo records because ordinary workspace snapshots exclude that directory. The inventory includes deleted paths even though they have no local bytes to capture. Existing Git stage state remains in the untouched index. The latest recovery snapshots reported so far are:

- workspace `/Users/ueli/.lv/o/3f08/c/d502ddfa8b65` with 302 files, digest `d502ddfa8b65be644cce002c5724ab3a8642adcd092b20db3d3e461ffa689c13`.
- repository records `/Users/ueli/.lv/o/0185/c/212788fc0f89` with 673 files, digest `212788fc0f89c3c99a57ec79bc5e8cf895a65c59bacf789430b03c334e7ab651`.

## Adoption preview result

The supported dry run exited 0 with 105 conflicts and 141 new or edited local paths to publish. The tool’s stop-and-report threshold is 50 conflicts. The local and fleet Git tips were both `2dab52f85178`, but adoption would replace 72 locally staged paths with the fleet stage. The preview collected 338 journal events and searched 2 commits of fleet history. Its samples include unpublished GIS retained-component, retained-font, and materialized-bundle work based on fleet versions that had not changed since the local base. No adoption, conflict acknowledgement, reset, overwrite, Git-stage change, or store publication was performed. The fresh coordinator head and unresolved writer-segment defect were independently observed. Safe convergence remains blocked until there is an owner-supported route that preserves the local Git stage and reconciles the conflicting source versions. Local verification of GIS continues using its held source.

At 02:27 UTC the repository remote-cache health probe recovered. This is separate from the local replica’s convergence status. The fleet still had zero idle workers in its readiness summary, with two ready records and four working. I submitted the exact Terrain history file through the normal capability-checked fleet test route while preserving both local builds. The dry-run adoption and its Git-stage consequences are unchanged.

The fleet Terrain request `20261211T022822912Z-58056-r3q7j4` returned exit 2 before worker placement. The scheduler said its content-store circuit was still open even though the direct cache health probe was reachable. It produced no Terrain result. Local execution remains in progress under the admitted grants.

An ordinary retry at 02:35 UTC also stopped before placement with the open content-store circuit. Neither fleet attempt changed the working tree or produced a test result. The five teaching paths in the broad local inventory were already absent, so their deletion status remains recorded with no local source bytes to copy. Both GIS verification processes continue locally.

## Conflict inspection follow-up

At 02:53 UTC a second read-only check found no newer coordinator handoff in the scoped GIS and worker tickets. The replica conflict listing applies to previously recorded lost edits and did not return current records during the bounded probe. The dry-run adoption output supplies candidate local and fleet hashes and a comparison reason, but no verified common-base bytes. The existing conflict extraction command writes a recorded loser to a file and cannot retrieve arbitrary current fleet versions. The current evidence therefore cannot support a conflict-by-conflict merge that preserves both sides. The live working tree, its Git stage, and the recovery copies are retained.

## Local recovery archives

At 03:09 UTC four independent local recovery archives were written under the ticket’s Git-ignored `🗑️generated` folder. Every archived file was hashed and compared to its original read-only snapshot, every symlink target was checked, and the archive entry counts match the snapshot manifests. These copies preserve the local bytes without a running snapshot keeper. The archive job read only the four captured roots and wrote only to the Git-ignored folder. The live worktree, Git index and replica state were left as they were.

- `convergence-scoped-source.tar.gz` contains 19,447 files and 22 symbolic links. SHA-256 `e56058c05128230287dbb3d5227f0136c11688a387514acbe8f4edcd5690c6d7`.
- `convergence-gis-ticket.tar.gz` contains 627 files and 0 symbolic links. SHA-256 `b15ac55c03576bbf1e749fbacc5a9d744900a2576ee4d47ceac06e8d43fd430d`.
- `convergence-worktree-delta.tar.gz` contains 302 files and 10 symbolic links. SHA-256 `7eacb69bc7cd4cc38249950b17f8edc3b55683c24d67c704def84deb5be27b6e`.
- `convergence-records-delta.tar.gz` contains 673 files and 0 symbolic links. SHA-256 `ddd2699a173f74c915e3210a6c70a041f4707642460dd0b33b9f3752b4cc9f3d`.

## December 12 recheck

All four verified local recovery archives were still present at 03:36 UTC. A bounded read-only replica status call timed out. The fleet’s worker inventory later returned zero ready or idle workers, two working, and a g1-m07 heartbeat age of 125,700 seconds. The archive and adoption-preview results remain the recovery and conflict evidence. The replica join and Git stage were left untouched while GIS continues locally.

At 07:46 UTC a bounded, read-only recheck confirmed that `g1-m07` still reports a stopped replica daemon and blocked shared-source trust. The coordinator head was 88 seconds old and 3,458 events ahead of the local cursor. The reported convergence record predates that gap. The documented join only offers whole-worktree adoption, and the scoped ticket scan found no newer coordinator handoff. The prior 105-conflict preview and 72 staged-path risk still preclude a safe join. The local worktree, Git index and recovery archives were left untouched.

At 07:57 UTC I verified eight files in supplemental archive `🗑️generated/convergence-gis-acceptance-2026-12-12.tar.gz` against their live bytes. This captures the newly changed Map and Terrain acceptance scripts and their notes, which postdate the four larger recovery copies. Archive SHA-256 `de3e9b6d3bc4da6dec562d96a976bb0728cfa54f8d5fd187471df2f4c3fffe95`. Run `20261212T075730434Z-21600-4cs6og` performed the comparison without changing the worktree or Git index.

At 09:24 UTC I checked the four members of `🗑️generated/convergence-map-command-2026-12-12.tar.gz` against their live source bytes. This preserves the final Map command-panel acceptance changes and physical success note. Archive SHA-256 `3ab9fa5e9a79a09365197338842264c9b73e485500b898e9170a0892e1385d36`. The previous recovery copies remain available.

At 09:58 UTC I verified 20 Terrain and signed-harness source files in local supplemental archive `🗑️generated/convergence-terrain-harness-2026-12-12.tar.gz`. Its SHA-256 is `1472b2723dd81a14d396b59275ab16f4cc99f25de9ec5762553b3a92e52d9f34`. The following routing-fixture update added the mock for the failure-hold helper and passed the focused suite. Live source and local Git stage remain preserved.

At 11:11 UTC `repo replica status --json` again identified this host as `g1-m07` and reported the daemon stopped. The persisted convergence status still says `converged`. The earlier conflict preview remains decisive for this pending join. A fresh audit found no GIS-path or cursor filter in the public replica commands and no separate coordinator handoff in the scoped records. There was no adoption or index write. At 11:12 UTC I verified the three current Terrain picker verification files against supplemental archive `🗑️generated/convergence-terrain-picker-wire-2026-12-12.tar.gz`. Its SHA-256 is `f4e7ee219fd3c6f4ae8bd537a752ef6068c1abbe638cd46383dc387e533b93ec`, run `20261212T111219174Z-45038-kd7w25`.

At 11:33 UTC I compared eleven files from the retained GIS3D request and renderer change against their members in `🗑️generated/convergence-gis3d-retained-admission-2026-12-12.tar.gz`. They matched. The recovery supplement has SHA-256 `0956af717b7c1c5ab704c8d3f7668118e63250ed3a6e15bee606441c155fff56`, recorded by `20261212T113339590Z-64547-se0a62`.

At 11:46 UTC I verified five signed retry helper files against the recovery copy `🗑️generated/convergence-gis-signed-retry-2026-12-12.tar.gz`. Its SHA-256 is `59c53ca24a7a90a7f0d710fa0ac1ce63516a702cb1a17cc1b59d4d3d27c20f5e`, run `20261212T114603705Z-76614-379pcs`. The 11:34 UTC fleet inventory still had zero idle or ready workers and classified `g1-m07` offline. The local index and replica state were preserved.

## Recovery After The December 12 Host Restart

At 17:54 CET on December 12, native status `20261212T165438693Z-27738-mdvxyw` showed g1-m07 reachable, daemon PID 2566, and the incoming queue down from 773,631 to 771,114 events. The live record was fresh and 45.7 GiB of disk remained. The trust record still had no verified shared-source timestamp, and status still reported 219 lost items. The replica is processing input. Earlier convergence notices concern their own rounds, so the last safe reconciliation decision remains in force. I left the shared source and verified recovery copies in place.

At 18:16 CET, `20261212T171644513Z-89969-zx8sc4` compared eight current Terrain diagnostic files to their local recovery archive `🗑️generated/convergence-terrain-exact-replies-2026-12-12.tar.gz`. Every member matched the live bytes. Archive SHA-256 `d94fa2897095106f2d4b91b9ecf21d8ec9130de78e19a72a522754cdad2178ac`.

At 18:52 CET, `20261212T175249234Z-16894-d1h1cl` checked the three live Terrain budget corrections and their verification report against the local archive `🗑️generated/convergence-terrain-bounded-picker-2026-12-12.tar.gz`. Every member matched. SHA-256 `383c254b5e6caf8a05bde9d797d3b77b9217e439c1529ba50585e4ea9827cb05`.

At 19:37 CET on December 12 the native status still showed g1-m07 synchronized with the store and daemon PID 2566 alive. The local convergence record advanced at 19:30 CET with an empty item list. The shared-source trust record still had no verified timestamp, and the CLI continued to report 219 lost items. The four verified recovery archives remain preserved. I did not force a new join or change the shared source or Git index.

The compact native follow-up run `20261212T183821782Z-39234-dec2mf` reported 763,140 incoming events, down from 771,114 at 17:54 CET. It confirmed the same 219 lost items and the same missing verification timestamp. The accessible Codex host history returned only this GIS thread, with no newer separate coordinator handoff.

At 22:03 CET local daemon PID 2566 was still publishing a fresh heartbeat. Its local convergence record advanced at 22:02 CET. The shared-source health record still had its previous timestamp. I preserved the new brush code, browser input and diagnostic note in `🗑️generated/convergence-gis3d-brush-2026-12-12.tar.gz`. The extracted files matched the live bytes in run `20261212T205957897Z-67197-czu7um`. Archive SHA-256 `b4512cfdc72a91c1fa002261cf749503251e33e348987f0cfed23ec67f5da231`.

Native status `20261212T212512645Z-41304-yf5y4a` showed 754,018 incoming events, down from 763,140. The live daemon still reports synchronization with the store. Its shared-source trust timestamp is still absent and the lost-item count is 219. This status shows ongoing replica work and leaves the full-convergence check open.

At 22:02 UTC on December 12, `20261212T220235352Z-14559-1zx40g` confirmed the live g1-m07 daemon heartbeat, a fresh daemon status publication and completed replay rounds. The existing shared-source trust record still has no verification time. The exact signed GIS cut remains held independently. No forced adopt or shared-worktree overwrite was used during the local image investigation.

The managed local replica restarted at 22:17:24 UTC on December 12. `20261212T222725588Z-32388-x0c0ln` confirmed PID 25957 was live under the fleet supervisor, and the daemon continued publishing fresh status. `20261212T222737553Z-32536-08fjx6` still found zero ready or idle workers and showed this host at the `repo-mcp` stage with `stage-failed`. The shared-source trust record still lacks verification. A fresh full status request reached its observation deadline and did not produce a new queue count. No forced adopt or replica restart was issued by this task.
