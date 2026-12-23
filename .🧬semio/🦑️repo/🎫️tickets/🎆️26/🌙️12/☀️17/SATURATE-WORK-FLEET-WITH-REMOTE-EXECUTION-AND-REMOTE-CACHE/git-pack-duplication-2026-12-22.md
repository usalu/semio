# Git pack duplication on the workers (2026-12-22)

Read-only investigation (landing freeze until 2026-12-23 09:30). No live source file was edited, no claim taken, no test run, no daemon or role restarted.

## Root cause

The fleet register still holds the superseded pack `pack-7f7b76c2803376f22e95ea365bbe1bd75cb994ac` as `put` (`.pack` 8,525,481,428 B, `.idx` 82,917,420 B, `.rev` 10,917,584 B, `.keep` 19 B). The hub no longer has these files, but their deletion was never published. Every worker therefore converges correctly, to a set that is wrong.

Evidence:

- Register put set under `.git/objects/pack` (newest snapshot plus all journal segments, without the old local-only `multi-pack-index`): 24 files, 18,050,532,476 B. This equals the `objects/pack` figure of g1-m02, m07, m08, m13, m15, m17, m18 in `partitions.json` to the byte.
- The same set without `7f7b` is 9,431,216,025 B, which is the hub (8.8 GiB). The excess per worker is 8,619,316,451 B (8.03 GiB). The published figures are bytes: 18.05 GB is 16.8 GiB, not 18.05 GiB.
- Containment: all 2,729,383 object ids of the `7f7b` index (read from the store blob) are in the hub pack `pack-f7b792638a39c3ae46011c414ad24cb603c06eb9`. Dropping `7f7b` loses nothing.
- Hub relay log: one consolidation reported `consolidated, count 8`; the register has deletes for 7 stems (06e6, 2831, 44c4, 7ae6, 92bb, c813, df0d, 2026-12-18 14:36). No delete event for `7f7b` exists in any segment or delete batch.

Why this is possible: retirement is mostly edge-triggered. The consolidator unlinks the files and writes `.git/semio-packs.json`; the daemon publishes deletions only for what it notices as missing and tracks. A missed stem is never looked at again by the consolidator, because it is not on its disk any more (`planPacksV1` reads only the directory).

Two level-triggered repairs exist in the Rust daemon, both dated after the 12-18 retirement or too late for it: `expand_retired_packs` (authorised stems still `put` in the register) and `🪦️engine-retire` `derive_retired_packs` (own pack gone from disk, newer own pack held, ids covered). Both symbols are in the running binary.

### Open point (not determined)

`derive_retired_packs` should retire `7f7b` on the hub by itself: by my offline evaluation the `.pack` is absent, `f7b` is newer, held and of the register's length, and coverage is complete. It has not done so, and `health.json` shows no `retire-uncovered` or `retire-idx-missing` fault. The hub `state.ckp` path book contains `7f7b…keep` but not `.pack`, `.idx` or `.rev`, which suggests the hub daemon has no applied row for them; `derive` does not depend on that, so this does not explain it. A scenario test reproducing "own pack retired, no applied row in the restored state" is the next step.

## Proposed fix 1: the consolidator reconciles the register with its disk (TypeScript, not applied)

It only authorises; the existing daemon (`expand_retired_packs`) publishes the deletions, and receivers remove the files. No daemon rebuild.

A stem is a ghost only when: the register holds its `.pack` as put by this origin, older than one hour; no file of the stem is on disk (so nothing is being written); and every id of its index (store blob) is in packs on this disk whose `.pack` and `.idx` are both in the register. An unreadable blob or one uncovered id authorises nothing.

```diff
--- 🔁️replica/🥾️bootstrap/🧺️packs/🟦️.ts
-async function coveredBy(pack:Names,kept:readonly Names[]):Promise<boolean>{
+/** 🛡️ Whether every object id of `pack` is in one of the `kept` indexes. */
+export async function coveredByV1(pack:Names,kept:readonly Names[]):Promise<boolean>{
   (and rename the one caller in planPacksV1)

--- 🔁️replica/🧱️consolidate/🟦️.ts
+/** 👻️ The pack stems the register still holds as puts of this origin although no file of them is left here and packs held here and in the register carry all their objects. */
+export async function ghostPacksV1(options:Readonly<{worktree:string;storeRoot:string;originId:string;manifest:ReadonlyMap<string,Readonly<{operation:string;hlc:string;sha256?:string}>>;now?:number;signal?:AbortSignal}>):Promise<readonly string[]>{
+ const {manifest,signal}=options,directory=join(options.worktree,".git","objects","pack"),now=options.now??Date.now();
+ const present=(await readdir(directory)).filter(name=>name.startsWith("pack-")),put=(name:string)=>manifest.get(`.git/objects/pack/${name}`)?.operation==="put";
+ const kept:NonNullable<Awaited<ReturnType<typeof readPackNamesV1>>>[]=[];
+ for(const name of present){
+  const stem=/^(pack-[0-9a-f]{40})\.idx$/u.exec(name)?.[1];
+  if(stem===undefined||!present.includes(`${stem}.pack`)||!put(`${stem}.pack`)||!put(name))continue;
+  const table=await readPackNamesV1(join(directory,name),{signal});
+  if(table!==undefined)kept.push(table);
+ }
+ const ghosts:string[]=[];
+ for(const [path,entry] of manifest){
+  signal?.throwIfAborted();
+  const stem=/^\.git\/objects\/pack\/(pack-[0-9a-f]{40})\.pack$/u.exec(path)?.[1];
+  if(stem===undefined||entry.operation!=="put"||present.some(name=>name.startsWith(`${stem}.`)))continue;
+  const [milliseconds,,...origin]=entry.hlc.split("-"),idx=manifest.get(`.git/objects/pack/${stem}.idx`);
+  if(origin.join("-")!==options.originId||now-Number(milliseconds)<3_600_000||idx?.operation!=="put"||idx.sha256===undefined)continue;
+  const table=await readPackNamesV1(blobPathV1(options.storeRoot,idx.sha256),{signal});
+  if(table!==undefined&&await coveredByV1(table,kept))ghosts.push(stem);
+ }
+ return ghosts.sort();
+}
@@ refreshConsolidationV1 (options gain originId), first statements of the try
+   if(options.storeRoot!==undefined&&options.originId!==undefined){
+    const {manifest}=await foldStoreV1(options.storeRoot,storeHeldFoldV1(options.storeRoot),signal),ghosts=await ghostPacksV1({worktree:options.worktree,storeRoot:options.storeRoot,originId:options.originId,manifest,now:clock(),signal});
+    if(ghosts.length>0){await authorisePacksV1(options.worktree,{retire:ghosts},clock());sink({version:1,event:"progress",stage:"consolidate",reason:"ghost-packs",count:ghosts.length});}
+   }

--- 🔁️replica/⌨️command/🟦️.ts (relay)
-refreshConsolidationV1({worktree:…,storeRoot:ownStore,minutes:consolidateMinutes},signal,sink)
+refreshConsolidationV1({worktree:…,storeRoot:ownStore,originId:machine.originId,minutes:consolidateMinutes},signal,sink)
```

Imports to add in consolidate: `blobPathV1` (📒️journal), `coveredByV1`. Check the manifest entry field names against `StoreFoldV1` when applying; this diff has not been type-checked.

### Tests to add first (not written into the tree)

- Vector file in `🧱️consolidate/🧬️schema`: register rows (stem, origin, age, ids), disk stems, expected ghosts. Cases: covered ghost; one uncovered id; any file of the stem still on disk; other origin; younger than one hour; covering pack not in the register; missing index blob.
- `🧱️consolidate/🧪️tests/🟦️.ts`: real git repo, `repack -a -d`, register rows for the removed packs, expect their stems; third-party oracle: the union of `git verify-pack -v` ids of the kept packs contains the ids of each ghost.
- Rust `⚙️engine/🧪️tests`: an authorised stem with no file and no applied row publishes the deletes, and a receiver removes all four files. Also the reproduction of the open point.

## Rollout

1. TypeScript change: runs from source on the hub only. The running relay (pid 36443, started 2026-12-21) must be restarted once through its normal supervisor; the first tick then authorises the ghost.
2. The running hub daemon publishes 4 deletes on its next publish pass. Workers apply them through normal sync and free 8.03 GiB each. No worker rebuild or restart.
3. Verify: `objects/pack` in `partitions.json` falls from 18,050,532,476 to 9,431,216,025 B.

Risk: the deletes pass the same delete gate as any other; if step 2 does not happen, the open point is the cause and needs the Rust reproduction.

## One-off reclaim before the code lands

No `repo` command does this: `repo replica` has no pack retire operation and `relay --once` does not consolidate. The existing mechanism is one authorisation on the hub, `authorisePacksV1(<worktree>, {retire:["pack-7f7b76c2803376f22e95ea365bbe1bd75cb994ac"]})` from `🧷️packgate/🟦️.ts`, which the running daemon picks up without a restart. It writes `.git/semio-packs.json` and causes fleet-wide deletes, so it was not run; it is the coordinator's decision. Do not delete files on workers by hand: the register would still hold them.

## Further findings (proposals only)

- Extra local data beyond the register: g1-m20 41 files, 24.11 GB (6.06 GB extra); m21 and m22 31 files, 23.2 GB (5.2 GB extra). `.git` listing is refused over the mesh, so whether these are `tmp_pack_*` or local repack packs is unknown. They remain after the fix.
- The Rust daemon defines `sweep_git_garbage` (`🌿️git/🧹️sweep/🦀️.rs`) but nothing calls it, and `rescueLocalPacksV1` (local-only packs) exists only in TypeScript, which workers do not run. So `tmp_pack_*` and local packs accumulate on workers. Proposal: call the sweep from the daemon's slow tier and port the rescue (write missing objects loose, then drop the pack). This needs a new daemon build and rollout.
- Cursor search index `.git/cursor/crepe`: m02 2.3 GB, m12 2.7 GB plus 0.14 GB, m07 1.2 GB spill plus 0.14 GB, several others 0.14 GB. Not ours and regenerable. Proposed `fleet-collect` class (module not edited): id `editor-index-cache`; paths `<worktree>/.git/cursor/crepe/*` (including `crepe-spill-*`); eligible only when no process holds a file below it open and the newest file is older than 24 h; report bytes; owner opt-in, since a developer's Cursor rebuilds it.
- `~/Library/Logs/semio-fleet-relay.log` on the hub is 7.2 GB. It needs rotation.
