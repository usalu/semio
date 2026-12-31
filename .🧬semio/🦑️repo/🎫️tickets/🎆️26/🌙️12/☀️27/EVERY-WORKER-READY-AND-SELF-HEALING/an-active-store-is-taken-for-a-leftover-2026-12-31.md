# 🕳️ The setup takes the active Rust store for a leftover (31 December 2026, 04:55)

Read in the source on live; the traces are measured from published records. Nothing touched, nothing tried.

## What happens
1. `repo cargo` builds in the plain store `.cache/b/r/m` when no receipt of an image exists. On the hub that folder holds only `m`; g1-m17 publishes for it "receipt missing, backing none", newest write 04:39 today.
2. `repo tools setup all` calls `retireOrphanedOriginalCompilerV1` (`🌱️birth/♻️retire/🟦️.ts`). `anchorlessStoreV1` says "orphaned" for every folder with entries but without `fixed.dir`, `fixed.dmg`, `image.json` or `storage-events.jsonl`. That is exactly the plain store.
3. If the script tools' compiler image exists (it does on all tight Macs) and at that moment no process has a file open in the store and no live lock lies in it, the store is renamed to `r.orphaned` and removed. The next build starts without its cache.

So on g1-m17 the rule did not fail: it is what made `r.orphaned`, and it goes on with it at every `tools setup all`.

## Traces
| Machine | Trace |
|---|---|
| g1-m17 | `r.orphaned` 10.8, 9.0, then 2.2 GiB (last count incomplete), newest file 30 December, 17:04; beside it a new `r` of 5.4 GiB |
| g1-m08 | `r.orphaned` 0.6 GiB, newest file 27 December |
| g1-m11 | had no `r`, only `r.orphaned` (page `tests-that-reach-live-cache.md`) |

How often it struck the fleet is not known: a removal that ends leaves no trace in the records.

## Is anything in it the only copy?
- By its place it is build output: the largest entries on m17 and m08 are `m/u/l` (build lanes), `m/build-telemetry`, `m/u/y`. It can also hold results not yet uploaded to the shared cache; these can be computed again.
- **Not shown** for the whole folder: the record names only the largest entries, and the remote listing does not show `.cache`.
- An existing automatism on m17 may remove it at any `tools setup all`. I have no way to stop that without acting on the machine.

## Cure: stage `a-plain-store-is-no-leftover-stage` (built 05:05, green 05:42)
- 3 files: `♻️retire/🟦️.ts`, its test, its fixture. Reach clean, one landing step. lean-builds agreed (05:08).
- The setup never moves `.cache/b/r` any more, whether a build runs or not.
- `r.orphaned` goes only if every name beside or in its `m` folder is declared rebuildable (the names of the compiler child, and `build-telemetry`, `timing`, `profile-guard.json`); else it stays and the names are said. Only the names at the top are looked at, not the files below.
- `-stranded-<ms>` folders: as before. The clean-up of a failed birth (`💀️birth.ts`) keeps its own way.
- Until it is live on g1-m17, a `tools setup all` there can still remove its `r.orphaned`.

## `~/.l` on the hub
- 22 folders of other checkouts, 24 to 88 KB each, all traces of test runs (their snapshot records name scratch folders). They carry no ownership record (`<name>.checkout`), so no sweep takes them; that costs no room here.
- So other checkouts do not explain the 15.8 GiB on g1-m03. Asked lean-builds.

**Answer of lean-builds (05:08), inferred from code and hub:** most likely stage overlays (`pool-<n>`, `warm-<n>`, `st-agent-…`, `trash-…`); a Mac below 32 GB keeps two for good. A collector exists; it would get a limit in bytes. The rescue folder `.r` stays, folders without a record are only reported. What an overlay holds alone is being measured on the hub (`holds-alone.py`).

## Where it can happen until the repair is live (05:30)
Image and plain store together: **g1-m08 (13.2 GiB of store), m02 (7.0), m17 (7.0), m10 (5.9), m14 (4.3), m11 (0.2)**, and the hub. Image but no plain store now: m03, m06, m07, m15, m16, m18, m20, m22. Safe: m21 (store is an image with a receipt). It needs a `repo tools setup all` at a moment when nothing uses the store.

g1-m17's `r.orphaned` was at 0.02 GiB at 05:20 (incomplete count), g1-m08's too at 05:21 (0.56 before). change-sets' list of g1-m17's unsent files names nothing below `.cache`; the sync does not carry that folder, so this proves little.

## Corrections and answers, 05:32
- **`r.orphaned` on g1-m17 and m08 is NOT shown to be gone.** I had read 0.02 GiB as "almost gone". Those counts broke off: the record gives each folder a share of 120 seconds and marks it "partial" when the time is over (`partitionCensusV1`). Against a deletion: g1-m17's free disk did not rise (37.0 at 04:24, 34.0 at about 05:31). Only g1-m11's count is whole: one file.
- **Does the readiness role start the setup by itself?** Tried on live's program with fake ports (`tools-under-hold.ts`): with `native` held and out of date it starts nothing, whatever else is out of date. With `native` held but current, or not held, it does start `tools` when its inputs change.
- Now: `native` is held and out of date on g1-m02, m10, m11, m14 and m17 (their own records name `tools` among the skipped stages). g1-m08 waits at `native` with a text of its own; read from its state, not tried. The hub is never set up by this role (read).
- The inputs of `tools`: `tool-setup/🔣️.json`, its schema, `worker-status/🤖️assistants/🔣️.json`, `package.json`.
- So the hold on `native` protects the six today. **When it is lifted, the repair must be live before.** Who started the setups that made the `r.orphaned` folders is not known.

**Shown at 05:31:** g1-m17's `r.orphaned` is still there: its newest record counts at least 12.09 GiB in 70489 files (count cut off). The largest entries it names are build lanes below `m/u/l`.

**Red run, 05:40:** on live's text 4 of 14 cases fail (exit 1), among them "the setup leaves the plain store of repo cargo where it is while no build runs". The fault is shown by a test now, not only read. Green run: queued.

**Green run, 05:42:** OFFICIAL yes, sum 3c773a82…, 8 of 8 files, 64 cases, 0 failed. Would-promote: ok, exit 0, 05:43. Owed: types (fast-landings). Not run: a real setup, a real image, any worker.
