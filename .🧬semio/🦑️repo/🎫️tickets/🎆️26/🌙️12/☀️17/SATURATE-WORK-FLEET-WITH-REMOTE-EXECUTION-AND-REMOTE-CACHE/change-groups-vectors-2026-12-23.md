# Half-sent changes of 22/23 December: test vectors

Data: `change-groups-vectors-2026-12-23.json` (11 cases). Times here are local (+01:00); `hlcMs` is UTC epoch milliseconds. Sources: origin journals (read only), coordinator notes, `~/.local/share/semio/{missing-half,outage-2026-12-23,remodel-testkit-stage,m13-*}`. Nothing was built or run. No half-sent case dated 22 December was found in these sources; all are 23 December.

## The four protections

- **G** grouping on the sender: everything one change needs is published as one unit, or nothing is.
- **A** atomic apply on the receiver: a unit is applied completely or not at all.
- **C** check before publishing: references, parse and `cargo metadata` of "published state + unit" must pass.
- **B** merge against the right base: a put whose base is not the current version is refused or merged.

The journal already groups puts (`set: {id,size}`), but by publish batch (3 to 124 files), not by change, and receivers do not apply a set atomically. "G: if declared" means G helps only when the author or tool declares the unit; a time window does not.

## Summary

| Case | G | A | C | B |
|---|---|---|---|---|
| draw 04:03 | if declared | no | yes | no |
| svg 07:42 | if declared | no | yes | no |
| remodel testkit | if declared | no | yes | no |
| replication 15:14 | if declared | no | yes | no |
| framework Cargo tug-of-war | no | no | partly | no |
| host-capacity gate 19:36 | no (complete) | no | yes, if it parses | no |
| m11 torn apply 19:57 | already complete | **yes** | no | no |
| lowpoly (m11) | yes, if held files hold the unit | no | yes | no |
| raster (m18) | if declared | no | yes | no |
| root Cargo 20:22 | if declared | no | yes | partly |
| m13 restart burst | no | no | partly | partly |

## Per case

**draw 04:03.** g1-m21 sent 5 manifests (set of 5), the new draw crates 23 min later (set of 25). Load broke 04:04 to 04:33; g1-m17 put the old drawing manifest back at 04:31. G: two batches, one change. A: nothing to join on. C: member paths do not resolve. B: bases were fine; the revert also named the current version as base.

**svg 07:42.** Export manifest at 07:41 names `📐️svg`; the crate arrived 08:09, the lock 08:14. G/A/C/B as draw. C must include `--locked`, or the lock edge stays broken.

**remodel testkit.** 17 manifests from g1-m01 (14:47 to 15:03); `engine` asks `reconstruct` for feature `testkit`; that manifest never left g1-m01. G: only if the unit is closed over unpublished edits. A: the file never arrived. C: feature resolution fails (a file-existence check alone misses it). B: not involved.

**replication 15:14.** Set of 89 imports `encodeSized`, `matchesEncoding`; the exporting file (written 07:35) was never published. 1 of 15 serving until a hand edit at 15:32. G: the missing half was 7.5 h older than the set. C: named exports must be checked, not only files.

**framework Cargo tug-of-war.** g1-m02 removed two members and deleted their files (18:41); g1-m17 and g1-m21 republished older manifest bytes (last 18:15). Broken 18:41 to 19:09. G: each put was whole. B: the 18:15 put named the current version (`b06aa8be88`) as base but carried old bytes, so a base check accepts it. C: would hold g1-m02's deletes, because the published manifest still lists the members; it does not stop the stale manifest, which was valid when sent. This needs detection of "bytes equal an older version" or ownership.

**host-capacity gate 19:36.** The set of 8 was complete but `📖️status/🟦️.ts` imported `readProcessStartV1` twice. 2 of 14 serving until 19:50. Only C helps, and only with a parse or type check, not reference resolution. A would deliver the broken set atomically.

**m11 torn apply 19:57.** The same set reached g1-m11 in two parts (importer about 19:57, `🔖️identity` about 19:59); promotion failed until about 20:06. Sender and content of this edge were right. Only A helps.

**lowpoly.** g1-m11 sent edited importers from 18:57, none of the new files (no base, held by the history query). 32 were hand placed (journal 19:35, 20:05, 20:14); g1-m11 sent them from about 20:21. G: yes only if a held member holds the whole unit; that trades breakage for silence, so the hold must be visible. C: references fail. B: no.

**raster.** `🧠️session` at 20:15 names `🧾️press-ledger`, which arrived 20:29 (set of 12). G: two batches. C: yes.

**root Cargo 20:22.** g1-m18 and 39 s later g1-m07 (no base) sent the root manifest without the new members. Six files hand placed 20:25 to 20:27; `Cargo.lock` still mismatched. C: yes, with full `cargo metadata --locked` (`--no-deps` proved nothing). B: would refuse g1-m07's base-less put of an existing path, but g1-m18's correctly based put alone already breaks.

**m13 restart burst.** 1,458 files differ or are unknown (596 absent on live), 43 listed as older than live. G and A: one huge unit would only overwrite atomically. C: stops broken references, not valid but stale content. B: protects the older files only if the base sent is the version the edit started from; a daemon that stamps the last applied version would pass them. Not verified.

## Consequences for the design

1. C prevents 8 of 11 cases and partly 2 more; it must run against the published state, not the sender's tree, and cover files, exports, features, members, lock and parse.
2. A is small and independent, and the only protection for the torn apply.
3. G needs a change-level boundary that also counts held and unpublished files.
4. No protection covers stale bytes with a current base (tug-of-war).

## Not verified

- Edges of draw, svg, testkit and root Cargo come from current live manifests or the staged copy, not the bytes at event time.
- Unpublished events have no hlc: testkit manifest `hlcMs` is null, replication uses the noted write time, m13 uses file mtime.
- m11 apply times are approximate, from a log summary.
- Why files stayed unpublished (m01, m11, m18, m21) is unknown or only read from code.
- m13 edges come from regexes over the saved copy and follow only targets absent on live.
- Each JSON case states its real total and its own open points; events are a relevant subset of at most about 30.
