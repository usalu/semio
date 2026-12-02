# Result H380: sole landing train (successor of H376/H374)
ready to land: n/a (train result)

Tool: MY/land1.sh <logdir> <id> <stage...> (repo land --rebase, nohup, SEMIO_LAND_CACHE=$HOME/.l-H380, lane H380). Logs: T/🗑️generated/H380/land-<id>.txt + train.log (MY = scratchpad f3e01f96..., T = ticket root). Foreground tool calls are capped at 180 s: poll with sleep 175 loops. Two lands in parallel work (clone overlays).

## Landed (11/30)
H379/stage (try3, 15:1x), H382/stage, H375/typefix, H392/H395 (repaired H395), H391/s1, H383, H391/s2, H391/s3, H396/stage-taxonomy, H386, H396/stage.
(Rollback ids are in coordination.md H380 lines.)

## Not landed
- H377/r285 (and the rest of the H355/warden chain r360 r355 r355s3 r355del r307 r298 rx15): 3 tries refused by load only (typecheck live-reds at 17:10: warden/🧪️tests/🟦️.ts(984,74) finalLinks, cargo/🚪️launcher/🟦️.ts(223,275); suite-law/tests capacity-grant timeouts + remote-execution cluster timing tests). Retry after H384 lands.
- H392/H373: rebase conflict in land/🔬️gates/🟦️.ts (needs restage on live).
- H384: old stage conflicted; H399 restaged (MY/H399/H384): try h384b was running at handover time (log land-h384b.txt).
- H394/stage: try1 tests gate refused (capacity timeouts + snapshot/🧭️closure test 2 failing: maybe stage-caused); try h394b was running (land-h394b.txt).
- H390: rebase conflicts in replica/🟦️.ts and replica/⌨️command/🟦️.ts after H382 landed (restage needed); H382/stage-2 follows it.
- Not tried: H381 (after H384), H387 (after H373), H361/h361, H293/h9194, H354 chain (needs H365), H347/H335/H365b, H349 schema+rest, H334, H369, H385, H389, H393, H341 (waits for H392 restage), baseline run (`repo land baseline` never run).

## State at 20:25 (context tight, stopping)
In flight (nohup, may finish after I stop; check T/🗑️generated/H380/train.log for END lines): h394b (MY/H394/stage; typecheck+suite-law... suite-law FAILED, tests FAILED at 2039 s: load-driven), h384b (MY/H399/H384; typecheck FAILED (live-reds), suite-law FAILED 786 s). Read reasons at the end of land-h394b.txt / land-h384b.txt (summary block after the last 'bench:' line).
Queue order for the next lander (coordinator, newest first): H397/stage (baseline-aware typecheck: removes live-red typecheck refusals), then H384 (H399 restage), H398, H400, then r285 chain (H377/r285 r360 r355 r355s3 r355del r307 r298 rx15), H392/H373 (needs restage on live: gates conflict), H387, H381, H390 (+H382/stage-2), H394, H361/h361, H293/h9194, H349, H347/H335/H365b, H334, H369, H385/H389/H393, baseline run.
Observed: most refusals are infra (120 s capacity-grant timeouts at load 50-65, cluster timing tests) or live typecheck reds; each full land takes 25-50 min.
