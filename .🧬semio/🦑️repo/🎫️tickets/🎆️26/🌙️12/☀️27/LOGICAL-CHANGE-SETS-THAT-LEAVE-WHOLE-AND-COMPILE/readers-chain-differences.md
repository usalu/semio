# ⚖️ Reader chain: where two texts say different things (31 December 2026)

For the coordinating session. Where both can stand unchanged, it says so. All days are December 2026.

## Decided by the coordinating session, 31 Dec 18:33

| Place | Decision | State |
|---|---|---|
| 1 walk | the join, only with proof by test; else the changing tree alone with `visitObservedTreeV1` kept | tests in step 1, not run; fallback stage prepared |
| 2 lock settlement | g1-m02's behaviour, and name every lockfile not started | added to step 2 |
| 3 reader | g1-m11's present one stays; **two checks are dropped and nobody is written to: a read no longer checks the executable bit, and reads nobody awaited are no longer waited for** | unchanged |
| 6 hash bound | 8 MiB stays | step 6 is out, with its test |

## 1. The churn walk (step 1, `visitChurningTree`)

A: g1-m02, `624bf846`, 31 Dec 16:06 (memory saving). B: `a-changing-tree-is-read-again` `4d774a0f` (re-reading a changing tree). **The chain's function is written by neither.** Both cannot stand unchanged: it is one function body.

| Place | A | B | In the chain |
|---|---|---|---|
| state | `copied` | `observed`, `dropped` | all three |
| what a retry covers | `const walked=confirmed??await retryOnConcurrentEditV1("snapshot",()=>inspect(),options);` (inventory only) | `last=await retryOnConcurrentEditV1("snapshot",async()=>{ const walked=await walk(…)` (inventory and capture) | B's extent around A's code |
| earlier captures | `let previous=last?.files; … previous?.get(path) … previous=undefined;` | `kept` map | `last?.files.get(path)`; `last` is replaced once the captures are carried |
| confirmed inventory | `if(confirmed){settled=true;break;}` | none | `return` out of the retried round |
| consumer fails | `if(ENOENT){delete mounted.…;return;}throw error;` | concurrent edit or a failure on a path that is still a leaf is thrown, else `drop()` | B |
| path vanished | `if(after===undefined){delete …;return;}` | `return drop();` | B, `drop()` deletes A's captured fields and the entry |
| "all copied" | `walked.files.get(path)!` | none | a dropped path counts as not copied |
| `prepareRetry` | `if(round>1)` | `if(observed)`, and once more after a drop in the last round | B |

A loses: nothing found in behaviour; nine lines are rewritten. B loses: its `kept` map (six lines). One line is added by the join, `delete entry.captured;` after each visit, which is what live's release of `kept` did. Only the queued tests can judge the join.

## 2. Lock settlement (step 2, `settleSnapshotCargoLocksV1`)

A: g1-m02, `172dd584`, 31 Dec 15:03. B: g1-m11, text of 29 Dec 19:49 (as carried by `both-checkout-readers-LATER…`).

```ts
// A, in the chain
while(terminal===undefined&&next<roots.length){ …
await Promise.all(Array.from({length:…},()=>worker().catch(error=>{terminal??={error};})));
if(terminal)throw terminal.error;
// B
while(next<roots.length){ …
const workers=await Promise.allSettled(Array.from({length:…},async()=>{ …
const failed=workers.find((worker):worker is PromiseRejectedResult=>worker.status==="rejected");if(failed)throw failed.reason;
```

Both wait for every started worker. A starts no new root after the first failure and throws the first in time. B loses in the chain: the remaining roots are no longer settled after a failure, and the error is not the first by worker index. In the chain's favour B would lose nothing else (its owned-child code is carried). The two cannot stand unchanged: same lines. B's `drain.test.ts` should pass with A (read, not run).

Added since: after the wait, the error also carries one line naming every lockfile that was not started ("Cargo lockfiles not started after that failure, so not settled: …", German in the same key). g1-m02's lines are unchanged; the two new lines stand before `if(terminal)throw terminal.error;`. After a cancellation nothing is added: the whole run is off and throws the signal's reason.

## 3. `withExistingCheckoutFilesV1` (step 2)

A: g1-m11, `d9b4de17`, 31 Dec 18:09, **in the chain**. B: g1-m11's older text of 30 Dec (`b4d76a8c`), carried by `both-checkout-readers-LATER…`.

| Point | A | B |
|---|---|---|
| ledger | path to checksum (`rows.files`) | path to checksum and executable bit (`readCheckoutRowObservationsV1`) |
| check of a read | checksum | checksum **and** `executableMode(…)===expected.executable` |
| largest file | `snapshot.bytes` | `extentPolicy.maximumFileBytes` |
| reads nobody awaited | not tracked | `pending` set, `finally{active=false;await Promise.allSettled(pending);}` |
| after the body | `files.clear()` | `active=false` |
| `has` after the signal | `false` | `true` while the body runs |

**Dropped, by decision:** the executable check of a read, and the wait for reads nobody awaited. Chain loses B's executable check and its wait for stray reads. Both can only stand unchanged under two names, which changes one of them; the author would choose. The new test `existing-files.test.ts` asserts A (`has` is false after the signal); B would fail that line.

## 4. Older lines of g1-m02 and g1-m08 (both 31 Dec 14:57)

g1-m02 `29ac7a62` and g1-m08 `1761fd97`, two lines each, the same:

```ts
// theirs
import {basename,dirname,join,relative,resolve,sep} from "node:path";
const rewritten=new Set(await settler({stage,files,signal,…}));
// chain (live)
import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
const rewritten=new Set(await withCheckoutStageV1(origin,stage,files,signal,stageProof=>{const input={stage,files,signal,stageProof,…};return settler(input);}));
```

Both Macs have newer texts of the file (`0507f81e`, `27300016`) that the chain holds in full. Nothing is lost.

## 5. g1-m11's older typed stage proof

`542796e6`, 31 Dec 17:08: 26 lines typing the proof as `CheckoutStageProofV1`. g1-m11's own newer `d9b4de17` has the untyped form live has. The chain keeps the newer one; `CheckoutSettlerV1` still has no `stageProof` member.

## 6. Hash bound

Decided: live's 8388608 stays. g1-m02's 1048576 and its `hash-memory` test are in no step; the stage is kept as `pairs-tree-visit-hash-bound-over-readers-stage-REJECTED-8-MiB-stays`. Read in step 5: its code only uses `protocol.hashInMemoryBytes`, which live has; none of its tests names the bound.

## 7. The stage proof in `CheckoutSettlerV1` (step 2): shown, not joined

A: g1-m11, `80bcacfb` (in its folder 31 Dec), `🔒️lock-settle/🟦️.ts`:
```ts
declare const checkoutStageBrandV1:unique symbol;
export interface CheckoutStageProofV1{readonly [checkoutStageBrandV1]:true}
export type CheckoutSettlerV1=(input:Readonly<{…;signal:AbortSignal;stageProof:CheckoutStageProofV1;…}>)=>…
```
In step 2: the brand and the interface. **Left out: the member `stageProof`.** B, live's `🟦️.ts` (and the chain's, which holds m02's, m08's and m11's newer checkout texts) lends the proof as `object`: `const proof=Object.freeze({}) as object`, `body:(proof:object)`, and hands it to the settler. An `object` is not a `CheckoutStageProofV1`, so the member would not type-check there (read, no compiler run). The two can stand together once the lending function types the proof, which is what g1-m11's own older checkout text `542796e6` does and its newer `d9b4de17` no longer does. For the author or the coordinating session.

## 8. Step 4: g1-m03's originals of `🔑️private-key/` against the stage

The originals are `6b27fd10`, `6eb6821d`, `37674685`, `547cf156` (the same texts as the stage `…-SUPERSEDED-do-not-land`) and the test `b5e330c0`. The reasons are the stage's own doc comment and schema text.

| Original | Stage | Why, and effect on the refusal |
|---|---|---|
| `privateKeyModeV1` and the policy value `othersMask`: only a file nobody but its owner may read can be a key | gone; the mode does not count | "a downloaded key that others may read is the more dangerous one". Stronger. The export is gone |
| `refusesCapturedFileV1({mode,firstLine,tracked,platform})` | `({firstLine,tracked})` | follows. Stronger |
| `requireCapturableFileV1(workspace,path,mode)`, async, reads the first line itself (`open`, `firstLineV1`) | `(workspace,path,mode,head)`, sync, gets the bytes the hashing read | saves a second read. A byte order mark is now skipped: stronger |
| called before the file is copied into the stage | the same again (decided 31 Dec): `copyCapturableFileV1` checks the source before the copy and the copy after it, and removes a refused copy | as strong as the original, and a file that turns into a key between look and copy is caught too. For such a file the bytes are on disk from the copy until the second look |
| python: `owner_only and …` | without it | same rule as the program |
| row `world-readable-fixture` (mode 0644, refused **false**) | row `world-readable-download` (mode 0644, refused **true**) | one expectation turned round. Stronger; an untracked world-readable fixture now stops a capture |
| test: `platform:row.platform` cast, folder prefix `semio-key-`, one public file, only `--help` checked for leftovers | no cast, prefix `key-`, six look-alikes, `--help`, `downloaded.pem`, `large.pem`, `SEMIO_LAND_CACHE` | more cases; short paths |

Headers, publication exceptions, both publication texts and every other row are the same.

## Both stand unchanged

g1-m08's statement "a named step never reuses a snapshot with fewer requested roots" and the stage's "a named step that asks for other files gets a snapshot of its own" are both in step 3.
