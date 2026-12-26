# 🩹 First Errors of `semio-plugin-tests-07-3` (tests)

Workspace `Cargo.toml`, revision `tree-20261225T1200`, checked on g1-server at 2026-12-25T17:09:57Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-09 -p semio-plugin-tests-20 -p semio-plugin-tests-07-3 -p semio-plugin-tests-05-3 -p semio-plugin-child -p semio-plugin-instance-ladders -p semio-plugin-window-kits -p semio-plugin-window-kits-rich -p semio-plugin-window-config-contract -p semio-plugin-window-config -p semio-plugin-window-config-mutation -p semio-plugin-window-config-registry -p semio-plugin-window-config-replace -p semio-plugin-window-config-original -p semio-plugin-window-transient -p semio-plugin-identity -p semio-plugin-transient-publication -p semio-os-shell -p semio-os-kernel-dsl-derive -p semio-os-kernel-dsl-derive-expand -p semio-os-kernel-dsl-derive-tests -p semio-os-dsl -p semio-os-dsl-module-tests -p semio-os-dsl-tests`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34)

```text
error: unexpected token, expected `;`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34:13
    |
 34 |               let fuel = context.fuel_remaining();
    |               ^^^
...
122 | / law!(a_rebind_hands_the_job_the_new_base_and_keeps_lending_the_last_payload, caller, {
123 | |     let mut app = completed_run(&mut caller).await;
124 | |     assert_eq!(payload(&app), Some(corpus("units") as u32));
125 | |     commit_count(&mut app, corpus("movedCount"), &mut caller).await;
...   |
129 | |     abort_and_close(&mut app, &mut caller).await;
130 | | });
    | |__- in this macro invocation
    |
    = note: this error originates in the macro `law` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34)

```text
error: unexpected token, expected `;`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34:13
    |
 34 |               let fuel = context.fuel_remaining();
    |               ^^^
...
132 | / law!(open_leaves_reach_a_parked_job_on_stream_and_abort_without_moving_the_generation, caller, {
133 | |     let mut app = completed_run(&mut caller).await;
134 | |     let streamed: Vec<i32> = fixture()["liveEdits"]["streamed"].as_array().expect("streamed").iter().map(|value| number(value) as...
135 | |     for (index, value) in streamed.iter().enumerate() {
...   |
145 | |     abort_and_close(&mut app, &mut caller).await;
146 | | });
    | |__- in this macro invocation
    |
    = note: this error originates in the macro `law` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34)

```text
error: unexpected token, expected `;`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34:13
    |
 34 |               let fuel = context.fuel_remaining();
    |               ^^^
...
148 | / law!(a_release_by_commit_reaches_the_job_after_the_rebind_of_that_commit, caller, {
149 | |     let mut app = completed_run(&mut caller).await;
150 | |     let moved = corpus("movedCount");
151 | |     stream(&mut app, 900, moved);
...   |
158 | |     abort_and_close(&mut app, &mut caller).await;
159 | | });
    | |__- in this macro invocation
    |
    = note: this error originates in the macro `law` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34)

```text
error: unexpected token, expected `;`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34:13
    |
 34 |               let fuel = context.fuel_remaining();
    |               ^^^
...
161 | / law!(an_accept_right_after_a_move_publishes_one_edit_over_the_moved_document, caller, {
162 | |     for dispatched in [true, false] {
163 | |         TOY_RESTATE.set(true);
164 | |         let mut app = completed_run(&mut caller).await;
...   |
182 | | });
    | |__- in this macro invocation
    |
    = note: this error originates in the macro `law` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34)

```text
error: unexpected token, expected `;`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34:13
    |
 34 |               let fuel = context.fuel_remaining();
    |               ^^^
...
204 | / law!(an_accept_right_after_a_move_waits_for_a_restatement_spread_over_ticks, caller, {
205 | |     TOY_RESTATE.set(true);
206 | |     let (mut app, units) = paused_run(&mut caller).await;
207 | |     let moved = corpus("movedCount");
...   |
211 | |     close(&mut app, &mut caller);
212 | | });
    | |__- in this macro invocation
    |
    = note: this error originates in the macro `law` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34)

```text
error: unexpected token, expected `;`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34:13
    |
 34 |               let fuel = context.fuel_remaining();
    |               ^^^
...
214 | / law!(an_accept_right_after_an_aborted_drag_never_publishes_the_dragged_value, caller, {
215 | |     TOY_RESTATE.set(true);
216 | |     let (mut app, units) = paused_run(&mut caller).await;
217 | |     let dragged = corpus("movedCount");
...   |
226 | |     close(&mut app, &mut caller);
227 | | });
    | |__- in this macro invocation
    |
    = note: this error originates in the macro `law` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34)

```text
error: unexpected token, expected `;`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34:13
    |
 34 |               let fuel = context.fuel_remaining();
    |               ^^^
...
229 | / law!(an_accept_of_a_job_that_never_catches_up_is_refused_by_name, caller, {
230 | |     TOY_RESTATE.set(true);
231 | |     TOY_STALL.set(true);
232 | |     let mut app = completed_run(&mut caller).await;
...   |
240 | |     close(&mut app, &mut caller);
241 | | });
    | |__- in this macro invocation
    |
    = note: this error originates in the macro `law` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34)

```text
error: unexpected token, expected `;`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫑️tests-07-3/../../🧪️tests/🧪️gesture/✊️tool-run-live-edits/🦀️.rs:34:13
    |
 34 |               let fuel = context.fuel_remaining();
    |               ^^^
...
255 | / law!(a_measured_running_run_reports_its_preview_rate_and_edit_delays, caller, {
256 | |     let mut app = toy_app(corpus("units"), &mut caller).await;
257 | |     set_target(&mut app, corpus("runningTarget"), &mut caller).await;
258 | |     start(&mut app, text(&fixture()["liveEdits"]["toolId"]), &mut caller).await;
...   |
286 | |     close(&mut app, &mut caller);
287 | | });
    | |__- in this macro invocation
    |
    = note: this error originates in the macro `law` (in Nightly builds, run with -Z macro-backtrace for more info)
```
