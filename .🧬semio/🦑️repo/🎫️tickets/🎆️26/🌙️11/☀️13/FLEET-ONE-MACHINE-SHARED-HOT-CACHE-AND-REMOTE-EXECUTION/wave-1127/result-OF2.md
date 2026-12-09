ready to land: OF2a (/Users/ueli/semio-wave-sp/1207/OF2/a, 5 files, no deps): every offload decline and fall-back reason has its own rate id. Everything else in the feedback row is covered by queued stages or is a stale lifetime counter; see below. (Proof state is in the last section.)

# OF2 (12/07): what produces `infrastructure` and `pin-failed` today

## 0. Dedupe
RX3a/b/c/d/f/g (over-ask, worker jobs, orphans, ready-loop retries), FX2a/b/c (stale launcher, pinned cool-down, failing condition named), TH3a (land fleet circuit, one attempt per gate), RX1b (typed infrastructure causes, queue line 278), RX2a-e + CS1/OPS1/OPS2 (store 503/507) and OF1 (unmapped-path, not-portable) own their parts. OF2 adds none of their files except none: its files are the metrics catalogue, the collector schema and test, and the fleet-status schema.

## 1. The feedback numbers are lifetime counters, not the last day
Sources: `repo fleet status --json` (offload, rates sections) and `.cache/f/offload-counters/` of this machine, sampled 12/07 22:00.
- The counters are one byte appended per event since 11/14 (`📊️counters/🟦️.ts`): `out 9958`, `fellBack 4077`, `refused 1041` are lifetime. `local 0`, `fleet 0` in the JSON are the compile slots held at this second (reader `🚀️offload/🦀️.rs`), not remote runs: the text line reads "0 running locally, 0 on the fleet; 9958 offloaded". Remote runs exist: 9958 lifetime, 9494 offloaded in the last 24 h (rates section), 686 in the last hour.
- The file mtime of each reason file is its last event. Last seen: pin-failed 11-24, unmapped-path 12-03, no-idle-machine 12-04, breaker-open 12-04, incomplete-inputs 12-04, queue-timeout 12-06 01:14, infrastructure 12-07 13:38. So `pin-failed 676` and `unmapped-path 3566` are history; `pin-failed` is 0 in every window of the fleet rates.
- Fleet rates (windows 15 min / 1 h / 24 h, all origins summed): `exec.offload.out` 144 / 686 / 9494, `exec.offload.fellback` 4 / 12 / 2469, `exec.decline.infrastructure` 2 / 6 / 2385, `no-idle-machine` 0 / 10 / 152, `queue-timeout` 0 / 1 / 44, `unmapped-path` 0 / 9 / 139, `incomplete-inputs` 0 / 3 / 42, `pin-failed` 0 / 0 / 0, `exec.decline.other` 2 / 8 / 560.
- The 24 h infrastructure fall-backs sit on few requesters: g1-m07 801, g1-m08 790, g1-m12 211, g1-m18 168, g1-m16 158, g1-m10 66, g1-m15 60. In the last hour the whole fleet had 12 (1.7 % of 698 attempts). Fall-backs fell by two orders of magnitude after the cache relief (OPS1 12/06 07:20, RX2, RC1).

## 2. What `infrastructure` and `pin-failed` are made of
Offload log of this machine (`.cache/b/r/m/u/x/offload.jsonl`, 12/03-12/06, last record 12/06 22:09; no log of 12/07 survives on any readable machine; per-day cause counts):
- full store, 507 (direct, memo, "Insufficient storage"): 219 on 12/04, 127 on 12/06. Fixed at the source by OPS1/OPS2 (image grown, cap on st_blocks), memo path stays by design: a full store sends the unit to a local compile at once.
- `offer preparation` (the bounded offer budget ran out while the inputs waited on a 503/507 store): 115 on 12/05, 22 on 12/06. Follows the store; RX1b names it `offer-budget`.
- `deadline N ms` (the fleet did not finish in 2x the local cost): 8-26 a day. A speed outcome, legitimate.
- `Content store answered 503 for cas/...` and unreachable: single digits per day since RX2. Owned by RX2/CB.
- worker killed (`exit 137 ... placed`), incomplete remote output, `requeue`, `operation lost`: a handful; legitimate and counted as causes already.
- Land gate (not this log): `incomplete fleet observation` (replica `workers()` snapshot not answered in time): fixed by RX3f/RX3g; TH3a stops the repetition.
`pin-failed` exists only when the operator sets `--offload=pin:<origin>` (`offloadPinV1`, `settle()` in `🚀️offload/🟦️.ts`): every local answer from a fixed list is relabelled `pin-failed` with `pin: <reason> <detail>`. Nobody pins since 11/24, so there is nothing live to fix; tree/toolchain pinning of a worker is not involved (the pin is the origin name, `PIN_ORIGIN`).
`no-idle-machine` is live (10 in the last hour, 152 in 24 h): workers shared with developers' own builds have no headroom (RX1 point 5); the over-ask that made it systematic is RX3a/b (queued), the stale-launcher offers are FX2a (queued).

## 3. The one defect not covered by any queued stage: 560 declines fall into `exec.decline.other`
`reasonsOf` in the metrics collector keeps the 11 reasons named in the catalogue and puts every other counter file into `exec.decline.other`. The offload reason enum has 24 values and the counters keep five causes beside them, so all of these were invisible in rates (24 h `other` 560, 6 % of all declines and 23 % of the fall-backs): `no-compatible-worker`, `path-dependent-output`, `remote-failed-local-redo`, `unreadable-input`, `inputs-too-large`, `no-endpoint`, `no-credential`, `toolchain-missing`, `crate-type`, `source-kind`, `final-wait`, `beyond-host-local`, and the causes `deadline`, `operation-lost`, `silent`, `requeue`, `breaker-open`. The collector test even expected `deadline` and `silent` to be "other" (8 = 6 + 2).

## 4. Stage OF2a (5 files)
- `📈️metrics/📇️catalogue/🔣️.json`: 17 counter ids `exec.decline.<name>` with en/de labels, `other` stays for names nobody declared.
- `🛰️collector/🧬️schema/🔣️.json`: the 17 ids join the `offload-reasons` source.
- `🚢️fleet-status/🧬️schema/🔣️.json` and its generated `🗜️runtime/🔣️.json`: the ids are rate metrics of `repo fleet status`; `deadline`, `operation-lost`, `requeue`, `breaker-open`, `no-compatible-worker`, `path-dependent-output` join the anomalous metrics (shown even when small). The runtime file is the output of its own generator logic (only the three expected lists differ from live).
- `🛰️collector/🧪️tests/🟦️.ts`: the counter-file test now expects `deadline` and `silent` as their own ids and only an undeclared name as `other`; new test "every declared offload reason and counted cause has its own decline id" reads the offload schema `Reason` enum with Python (independent oracle) and requires an id for every value but `cancelled`.

## 5. Fall-backs that remain and why they are legitimate
`local-slot` and `cheap` (a free local slot or a unit cheaper than a round trip), `not-portable`/`unmapped-path`/`crate-type`/`source-kind` (OF1 and by design), `deadline` and `offer-budget` (fleet slower than compiling here), 507/503 memo (a full or busy store sends work home at once), `no-idle-machine` while workers carry developer builds, `worker-policy`, `cancelled`. Not legitimate and already queued: stale launcher offers (FX2a-c), over-asked memory (RX3a/b), incomplete observation (RX3f/g, TH3a).

## 6. Follow-ups not staged
1. The offload line of `repo fleet status` still prints lifetime counters first; it should print the 24 h rates of the same section next to them and mark reasons idle for a day as dormant (Rust renderer, `fleet-status/🖨️render`, plus fixtures; host memory did not allow a Rust proof now).
2. `settle()` relabels pinned declines as `pin-failed` and drops the underlying reason from the counters; count the cause (`pin-<reason>`) when pin mode is used again.
3. The 12/07 offload log of the requesters with the 801/790 infrastructure fall-backs (g1-m07, g1-m08) is not readable from here; after OF2a and RX1b the causes show in rates per origin.
