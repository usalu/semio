ready to land: n/a (train B result, lane H374; successor of H359, which stayed active and kept launching lands with its own scripts)

Tools: MY/H374/land1.sh <logdir> <id> <stage>... (repo land --rebase, nohup), logs MY/H374/logs/land-<id>.txt + train.log (the wave folder 🗑️generated/ was swept at ~11:19, so logs live in the scratchpad now). remerge.py/bases.py from MY/H329.

Split with H359 (its 11:06 note): H359 lands J, H337/wire, H344, H334 (+H288/stage-observed); H374 lands H336, H371, H349, H338 and the Rust stages.

| stage | outcome |
|---|---|
| H356/I | LANDED 11:05 by H359's in-flight run (stage-I-20261130T100516-1e36f2), before H371 could go first |
| H371/stage | LANDED 11:13 (H371-20261130T101301-f2e0b6; cutoff test base 3-way merged over I via remerge.py) |
| H356/J, H337/wire | landed by H359's launcher (J 11:17 stage-J-20261130T101702-034cfd; wire landed too, stage-H337-fleet-wiring-20261130T105013-fecf60) |
| H338/stage (MY/H375/H338) | LANDED 12:06 (stage-H338-content-only-keys-20261130T110609-81bdbb, 19 files; script.ts re-merged by --rebase) |
| H336 (MY/H364/H336) | LANDED 12:20 (stage-H336-central-runs-open-ticket-protection-watermark-20261130T112020-5a1dd1, 49 files, 4th try; earlier tries: stale ready/🟦️.ts after a long gate, lost logs) |
| H372/stage (MY/H372/stage, lane set to H372) | NOT LANDED. Try c: suite-law and tests passed, typecheck FAILED only on a live-red (peer's 11:04 live edit of storage/enforcement/budget/opening/reset/recovery/tests/🟦️.ts(32,225), ownedWorkspaceOfV1 string|undefined); I added that one-line fix ('as string') to the stage as 4th file. Tries d and e died with ENOSPC (see finding). Retry when the cas volume has 12 GiB free |
| H349, H341, H331 -> H343, H347, H335, H355 chain | not reached (see below) |

Finding: land overlays live on ~/.cache/semio/cas (83 GiB volume, 12 GiB free) and are 11.5 GB full copies; concurrent lands (H285, H288, H369, H335, H377b, mine) fill it and kill each other with ENOSPC. Serialize lands or make the overlay a clone.

Not reached: H349 (unsplit restage needed after H372: H356/H349b 3 stale bases, H349a is red), H341/H331/H343 (wait for H373 LANDED; exit code 3 = unverified, retry), H347 and H335 (H375 repairs; H335 overlay was running at 12:36 by another lane), H355 chain (H368/p355r, p355s3, p355del). H337/wire, J, H344, H334, H288 belong to H359's launcher.
Landed by me: H371, H338, H336. Logs: MY/H374/logs.
