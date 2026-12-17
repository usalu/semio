# Hub wasm pass fails on grant growth wait (dec14-launch-72)

## What the log shows
- `semio_s_artifact_stdio_semio_kit_member` needs 4874 MB, grant 4553 MB. The grant is 4553 MB because the unit before it (`animation_member`) grew it to exactly its own prediction. The unit itself fits that grant; only the driver overhead (321 MB) is missing, so this is the **overhead growth** path (`Stage::settle`, `overhead_wait` = 30 s, `waitMilliseconds` of the notice = 30000 -> "at most 1 min"). The 300000 ms (5 min) of the growth schema is the wait of the other path (unit above the grant) and was never used here.
- The overhead wait ends after 30 s + 30 s grace ("got no grant growth within 1 min"). That outcome is deliberately ignored: the unit then runs alone with the rest of the grant. So the unit is NOT refused for memory; the notice text "the host may be busy, retry" is misleading for this path (left as is).
- The unit then queued "place 2 of 2" for 62..122 s and exited **75** (`[admission-tempfail]`), cargo exit 101, pass `exit 101, 0/1 component(s) linked` (the same happened to `value_member`, `animation_member`, `model_member`, `document_member` earlier and each was merely requeued by Cargo's rerun).

## Root cause
The wrapper (`await_admission` in `🎟️admission/🦀️.rs`, `ADMISSION_TEMPFAIL` = 120 s, schema `bounds.tempfailMilliseconds`) starts its clock at connect and counts **every** `admitted:false` line, whether the broker answers because the unit waits in the queue or because it waits for its grant to grow. The broker's growth wait (60 s overhead, up to 5 min main) is bounded by its own policy, but the wrapper's 120 s bound swallowed it: 60 s of growth + 62 s of queue > 120 s -> tempfail. A main growth wait (300 s) could never complete before the wrapper gave up (the test even asserted `tempfail < growth wait`). The tempfail bound exists only to free the Cargo unit locks a queued unit holds.

Whole-pass failure: Cargo cannot requeue one unit; a unit that exits 75 ends the cargo run (101). The existing outer layer (`retryWhenTempfailV1`, "running the build again in 5 s (run 1, 1 of 3 ...)") reruns it warm; the native-build component pass reports the 101 before that. Exit 75 units in this log: both failed units (`kit_member`, `value_member`) exited `status: 75`, not another status.

## Fix (schema-first, wire change)
- `VerdictV1` gets `growing` (const true, only with `admitted:false`): the broker marks every line sent while the unit waits for grant growth (TS broker `verdict(socket,false,true)`, native broker `queued`). Schema: `🎟️admission/🧬️schema/🔣️.json`; protocol digest in `📦️packages/🦀️rust/Cargo.toml` regenerated (`4f116115...`; independent Python oracle reproduced the old digest 5a20797e... first).
- Wrapper: `queue_window` reopens the 120 s window with every growing line and once after the last one; only queue time counts against the unit locks. Growth is bounded by `growth.waitMilliseconds`; a unit that can never fit stays refused at once (`beyond-host` / `no-host-fits`), unchanged.
- Notices ("asking", "waiting" every 30 s, cancel on abort) already existed and are untouched.

## Tests
- TS `🧪️tests/📈️growth/🟦️.ts`: heartbeats of a real growth wait equal `{v:1,op:"verdict",admitted:false,growing:true}`; protocol digest tests pass (manifest equals running schema).
- Rust `🎟️admission/🦀️.rs` `a_wait_for_growth_does_not_count_against_the_tempfail_bound`; broker `🛰️broker/🧪️tests/🌱️growth/🦀️.rs` asserts the growing line.

# Second fix (PROPOSED, NOT APPLIED): the tempfail window follows queue progress

Launch 73: growth was granted in 0 s, but `semio_s_artifact_stdio_semio_animation_member` sat at "place 1 of 2, 2 running units hold 2708 of 2849 MB, waited 121 s" and exited 75, so the pass (101) was thrown away although the running units were compiling and would finish. The first fix only excludes growth waits; pure queue time behind progressing units still counts.

## Design
- Rule: a unit tempfails only when the broker queue made **no progress** for `bounds.tempfailMilliseconds` (real stall such as a stuck holder). Progress = the broker started a unit or a unit left the broker (done, disconnect, cancel); this is also exactly when a place drops, the running set changes and held bytes are released. RSS jitter is deliberately not progress (a stuck holder's RSS is stable but a sampling fluctuation must not hold the locks forever).
- Wire (schema-first, `VerdictV1`): every `admitted:false` line carries `progress` (integer >= 0, monotonic per broker). The growth line (`growing:true`, first fix) carries no progress and keeps reopening the window. The bare `{"v":1,"op":"verdict","admitted":false}` is no longer sent or accepted (no legacy). Protocol digest changes again: regenerate it with the Python oracle (see plan) and put it in `📦️packages/🦀️rust/Cargo.toml`.
- Wrapper window law (one function, TS twin + JSON vectors): per received line `reopen = growing || wasGrowing || progress != lastProgress`; `began = now` on reopen; `lastProgress = progress` for non-growing lines; tempfail when `now - began >= tempfailMilliseconds` after a non-admitted line. Baseline `lastProgress = 0`, so the first line reopens harmlessly.
- Growth and queue are bounded elsewhere (growth policy waits; the queue by a stalled-holder watchdog `bounds.stallMilliseconds`/`holder*` of the brokers), so keeping Cargo's locks while the queue moves cannot starve: a stall of 120 s still frees them.

## Proposed diff
Paths: `A` = `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission`, `N` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker`.

### 1. `A/🧬️schema/🔣️.json` (`definitions.VerdictV1.properties`)
```diff
         "growing": {
           "description": "...(first fix)...",
           "const": true
-        }
+        },
+        "progress": {
+          "description": "Only with `admitted` false and without `growing`: how many times this broker started a unit or lost one (done, disconnected, cancelled) so far. It never decreases. The wrapper opens its `tempfailMilliseconds` window anew whenever it differs from the last line: a unit tempfails only after the queue stood still for that long, never while the units ahead of it make progress.",
+          "type": "integer",
+          "minimum": 0
+        }
```
Also extend the `description` of `Policy.bounds.tempfailMilliseconds`'s neighbour text (line ~69 "Every client-to-broker request ends in a verdict...") with: "the wait counts only while the queue stands still".

### 2. `A/🟦️.ts` (TS broker)
```diff
-  const verdict = (socket: Socket, admitted: boolean, growing = false): void => { if (!socket.destroyed) socket.write(`{"v":1,"op":"verdict","admitted":${admitted}${growing ? ",\"growing\":true" : ""}}\n`); };
+  let progress = 0;
+  const verdict = (socket: Socket, admitted: boolean, growing = false): void => { if (!socket.destroyed) socket.write(`{"v":1,"op":"verdict","admitted":${admitted}${growing ? ",\"growing\":true" : admitted ? "" : `,\"progress\":${progress}`}}\n`); };
```
and `progress++;` directly after each of: `running.add(follower);` (~810), `running.add(entry);` (~821), `running.delete(entry);` in the leave function (~841, together with the `waiting.splice` above it: put it once after `if (index >= 0) waiting.splice(index, 1);`), and `running.delete(entry);` of the `done` branch (~1186). (`let progress` must be declared before `verdict`, i.e. before line 746; all sites are inside `startAdmissionBrokerV1`.)

### 3. `N/🦀️.rs` (native broker)
```diff
-struct Book { entries: BTreeMap<u64, Entry>, next: u64, frozen: bool, completed: u64 }
+struct Book { entries: BTreeMap<u64, Entry>, next: u64, frozen: bool, completed: u64, progress: u64 }
```
```diff
     fn discard(&self, book: &mut Book, id: u64) -> Option<growth::Grown> {
-        let grown = book.entries.remove(&id)?.grown?;
+        let removed = book.entries.remove(&id)?;
+        book.progress += 1;
+        let grown = removed.grown?;
         self.account.shrink(grown.extra_bytes);
```
```diff
-        if started { self.changed.notify_all(); }
+        if started { book.progress += 1; self.changed.notify_all(); }
         started
```
```diff
-        if !say(&mut writer, r#"{"v":1,"op":"verdict","admitted":false}"#) {
+        if !say(&mut writer, &format!(r#"{{"v":1,"op":"verdict","admitted":false,"progress":{}}}"#, book.progress)) {
```
(`say` takes `&str`; `book` is the live guard at that line. If `say` is generic over `AsRef<str>` nothing else changes.)

### 4. `A/🦀️.rs` (wrapper)
```diff
-    growing: AtomicBool,
+    growing: AtomicBool,
+    progress: AtomicU64,
```
(add `AtomicU64` to the `use std::sync::atomic::{...}` import at line 25) and in `Broker::connect`: `growing: AtomicBool::new(false), progress: AtomicU64::new(0),`.
```diff
-            Ok(line) => { let line = line?; self.growing.store(line.trim_end() == GROWING_VERDICT, Ordering::Release); decode_verdict(line.trim_end()) }
+            Ok(line) => {
+                let line = line?;
+                let line = line.trim_end();
+                self.growing.store(line == GROWING_VERDICT, Ordering::Release);
+                if let Some(progress) = queue_progress(line) { self.progress.store(progress, Ordering::Release); }
+                decode_verdict(line)
+            }
```
```diff
-        r#"{"v":1,"op":"verdict","admitted":false}"# | GROWING_VERDICT => return Ok(false),
-        _ => {}
-    }
+        GROWING_VERDICT => return Ok(false),
+        _ if queue_progress(line).is_some() => return Ok(false),
+        _ => {}
+    }
```
New function next to `decode_verdict`:
```rust
/// 🔢️ The `progress` of a queue line `{"v":1,"op":"verdict","admitted":false,"progress":N}`, `None` for any other line.
/// @see ./🧬️schema/🔣️.json (`VerdictV1.progress`)
fn queue_progress(line: &str) -> Option<u64> {
    line.strip_prefix(r#"{"v":1,"op":"verdict","admitted":false,"progress":"#)?.strip_suffix('}')?.parse().ok()
}
```
Replace `queue_window` by a type with the one law:
```diff
-/// 🪟️ Opens the window ... (first fix text)
-fn queue_window(began: &std::cell::Cell<Instant>, was: &std::cell::Cell<bool>, growing: bool) {
-    if growing || was.get() { began.set(Instant::now()); }
-    was.set(growing);
-}
+/// 🪟️ The window of `ADMISSION_TEMPFAIL`: it opens anew with every line of a growth wait, with the first line after it and whenever the queue made progress (`progress` differs from the last queue line), so only a queue that stood still for the bound frees the unit locks Cargo holds; equals `tempfailAtV1` and the `windows` vectors of `🧪️tests/⌛️deadlines/tempfail.json`.
+/// @see ./🧪️tests/⌛️deadlines/tempfail.json
+struct Window { began: std::cell::Cell<Instant>, growing: std::cell::Cell<bool>, progress: std::cell::Cell<u64> }
+
+impl Window {
+    fn new() -> Self { Self { began: std::cell::Cell::new(Instant::now()), growing: std::cell::Cell::new(false), progress: std::cell::Cell::new(0) } }
+    fn see(&self, growing: bool, progress: u64) {
+        if growing || self.growing.get() || progress != self.progress.get() { self.began.set(Instant::now()); }
+        self.growing.set(growing);
+        if !growing { self.progress.set(progress); }
+    }
+    fn waited(&self) -> Duration { self.began.get().elapsed() }
+}
```
```diff
-        let (began, was) = (std::cell::Cell::new(Instant::now()), std::cell::Cell::new(false));
-        await_admission(|| { let admitted = broker.verdict(ADMISSION_SILENCE)?; queue_window(&began, &was, broker.growing.load(Ordering::Acquire)); Ok(admitted) }, ADMISSION_TEMPFAIL, || began.get().elapsed())?;
+        let window = Window::new();
+        await_admission(|| { let admitted = broker.verdict(ADMISSION_SILENCE)?; window.see(broker.growing.load(Ordering::Acquire), broker.progress.load(Ordering::Acquire)); Ok(admitted) }, ADMISSION_TEMPFAIL, || window.waited())?;
```
Existing test `silent_broker_is_dropped_and_asked_again` (line ~1205): the scripted line `{"v":1,"op":"verdict","admitted":false}` becomes `{"v":1,"op":"verdict","admitted":false,"progress":0}`; the other test `a_wait_for_growth_does_not_count_against_the_tempfail_bound` is rewritten as below.

### 5. `A/🔁️tempfail/🟦️.ts` (TS twin of the law)
```ts
/** 🪟️ The instant (ms since the request) at which the wrapper tempfails for the queue lines it received, `undefined` when it never does: the window opens anew with every growth line, the first line after one and every change of `progress`.
 * @see ../🧪️tests/⌛️deadlines/tempfail.json */
export function tempfailAtV1(lines:readonly Readonly<{atMs:number;growing?:boolean;progress:number}>[]):number|undefined{
 let began=0,was=false,seen=0;
 for(const line of lines){
  const growing=line.growing===true;
  if(growing||was||line.progress!==seen)began=line.atMs;
  was=growing;if(!growing)seen=line.progress;
  if(line.atMs-began>=ADMISSION_BOUNDS_V1.tempfailMilliseconds)return line.atMs;
 }
 return undefined;
}
```
(export it from `A/🟦️.ts` next to `failureLineV1` if that file re-exports the tempfail module.)

### 6. JSON vector `A/🧪️tests/⌛️deadlines/tempfail.json` (new top-level key `windows`; the `growthWaitMilliseconds` of the first fix stays)
```json
"windows": [
  {"name": "a queue that stands still", "tempfailAtMs": 120000, "lines": [
    {"atMs": 30000, "progress": 0}, {"atMs": 60000, "progress": 0}, {"atMs": 90000, "progress": 0}, {"atMs": 120000, "progress": 0}]},
  {"name": "a queue that moves every 90 s", "tempfailAtMs": null, "lines": [
    {"atMs": 30000, "progress": 3}, {"atMs": 60000, "progress": 3}, {"atMs": 90000, "progress": 4}, {"atMs": 120000, "progress": 4},
    {"atMs": 150000, "progress": 4}, {"atMs": 180000, "progress": 5}, {"atMs": 210000, "progress": 5}, {"atMs": 240000, "progress": 5},
    {"atMs": 270000, "progress": 6}, {"atMs": 300000, "progress": 6}]},
  {"name": "a queue that moved once and then stopped (launch 73, 121 s)", "tempfailAtMs": 150000, "lines": [
    {"atMs": 30000, "progress": 3}, {"atMs": 60000, "progress": 4}, {"atMs": 90000, "progress": 4}, {"atMs": 120000, "progress": 4}, {"atMs": 150000, "progress": 4}]},
  {"name": "growth then a stalled queue", "tempfailAtMs": 240000, "lines": [
    {"atMs": 30000, "growing": true, "progress": 3}, {"atMs": 60000, "growing": true, "progress": 3}, {"atMs": 90000, "growing": true, "progress": 3},
    {"atMs": 120000, "progress": 3}, {"atMs": 150000, "progress": 3}, {"atMs": 180000, "progress": 3}, {"atMs": 210000, "progress": 3}, {"atMs": 240000, "progress": 3}]}
]
```
(check of case 3: first line reopens at 30 s (progress 3 != 0), 60 s reopens (4), then 90/120/150 stand still: 150-60 = 90 s < 120 s, so extend the case to `{"atMs": 180000, "progress": 4}` with `tempfailAtMs: 180000`; the implementer must verify every `tempfailAtMs` by running `tempfailAtV1` and the Python oracle, not by trusting this hand arithmetic.)
The vector schema of the tests dir (`🧪️tests/⌛️deadlines/🟦️.ts` validates `tempfail.json`? if a schema exists, add `windows` to it).

### 7. Tests
- TS `🧪️tests/⌛️deadlines/🟦️.ts` or `🔁️tempfail` test: `for(const row of tempfailVectors.windows) expect(tempfailAtV1(row.lines),row.name).toBe(row.tempfailAtMs ?? undefined)`; and a Python oracle (`python -I`, same pattern as `🧪️tests/📈️growth/🐍️.py`) computing the same law from the same JSON and compared to the TS result (the third-party/independent implementation the rules demand).
- TS broker (`🧪️tests/📈️growth/🟦️.ts` style rig or a new `🧪️tests/🔁️queue-progress/🟦️.ts`): two units, a parent grant that fits one; first runs, second queues. Assert the queued unit's heartbeat lines equal `{v:1,op:"verdict",admitted:false,progress:N}` with the same N while the first runs, and a larger progress after the first sends `done`; assert the line is never sent bare.
- Rust wrapper (`A/🦀️.rs` tests): replace `a_wait_for_growth_does_not_count_against_the_tempfail_bound` by `the_window_follows_the_progress_of_the_queue`: `queue_progress` parses `...,"progress":7}` and rejects other lines; `decode_verdict` accepts queue and growing lines and rejects the bare line; `Window::see` with `began` backdated by `ADMISSION_TEMPFAIL` (via `window.began.set(Instant::now() - ADMISSION_TEMPFAIL)`): same progress keeps it elapsed, a new progress reopens it, a growing line reopens it, the first line after growth reopens it; assert `include_str!("🧪️tests/⌛️deadlines/tempfail.json")` contains `"windows"` (ties the vector file to the test; the wrapper crate has no JSON dependency).
- Rust native broker (`N/🧪️tests/🌱️growth/🦀️.rs` rig, `Unit::answer` also records `progress` of each queue line): two units against a one-unit grant: lines of the waiting unit repeat one `progress`, then a larger one after the first unit sends `done`; every queue line has a `progress`.
- Digest: update `📦️packages/🦀️rust/Cargo.toml` `protocol` with the Python canonicalisation used for the first fix (sorted keys, annotation strings dropped, compact JSON, sha256 over the `WireProtocolV1` definitions); then `repo test-file` the `🔏️protocol` test must pass.
- Order of work after launch 73 serves: apply the first fix's held Rust runs, then this diff, then re-run: TS growth/protocol/deadlines tests, `semio-build-scheduler` bin tests (`tempfail`, `window`, `growth`), `semio-framework-repo-cargo-broker` growth tests.
