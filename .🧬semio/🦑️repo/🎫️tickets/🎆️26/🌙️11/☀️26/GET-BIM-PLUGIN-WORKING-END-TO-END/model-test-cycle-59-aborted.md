# 🧪 Model Workspace Test Cycle 59

- started: 11-28 16:34, ended: 11-28 19:34, bless: 1
- exit: 101
- ok binaries: 0, failed binaries: 0, failed tests: 0

## Compile errors
```
135264:error[E0433]: cannot find `set_space_conditions` in `mutations`
135265-   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/📦️packages/🦀️rust/🪞️mirror/././././../../../../📌️panels/🔍️properties/🧪️tests/🔬️unit/🦀️.rs:138:336
135266-    |
135267-138 | ...s::any::schema::mutations::set_space_conditions::SetSpaceConditions::stating("sp-a", &record))).expect("applies")
135268-    |                               ^^^^^^^^^^^^^^^^^^^^ could not find `set_space_conditions` in `mutations`
135269-    |
135270-help: consider importing this struct
--
135294:error: could not compile `semio-s-artifact-bim-model-gestures` (lib test) due to 1 previous error; 13 warnings emitted
135295-warning: build failed, waiting for other jobs to finish...
135296-[admission] unit semio_s_artifact_bim_model_bim needs about 2886 MB but its memory grant is 1536 MB: asking the host to grow the grant by 1350 MB (at most 15 min) / Einheit semio_s_artifact_bim_model_bim braucht etwa 2886 MB, ihre Speicherzuteilung beträgt aber 1536 MB: der Host wird gebeten
135297-[capacity] admitted cargo-growth: 1 job(s), 1350 MB reserved (6420 MB available, 2048 MB floor)
135298-[admission] unit semio_s_artifact_bim_model_bim: the memory grant grew to 2886 MB after 0 s / Einheit semio_s_artifact_bim_model_bim: die Speicherzuteilung ist nach 0 s auf 2886 MB gewachsen
135299-[cargo:test] still running after 9980 s
135300-[repo] still working after 10054 s; last phase started: source.served
--
238460:error[E0308]: mismatched types
238461-   --> semio-plugin-guest-contract-0.1.0/../../🎟️original-actor-context/../../⚛️reactor/🎟️context/🌉️call/🦀️.rs:106:260
238462-    |
238463-106 | ...leanup_fault_retirement),(&*self.fault,&*self.retirement)]{let quote=close_source_slot_quote(source,retirement,copy)?;if quote.2...
238464-    |                              ^^^^^^^^^^^^ expected `&Option<OriginalTurnFailure>`, found `&Option<Fault>`
238465-    |
238466-    = note: expected reference `&Option<semio_framework_job::OriginalTurnFailure>`
--
238469:error[E0308]: mismatched types
238470-   --> semio-plugin-guest-contract-0.1.0/../../🎟️original-actor-context/../../⚛️reactor/🎟️context/🌉️call/🦀️.rs:106:273
238471-    |
238472-106 | ...elf.fault,&*self.retirement)]{let quote=close_source_slot_quote(source,retirement,copy)?;if quote.2!=0{return Ok(quote)}}Ok((0,D...
238473-    |              ^^^^^^^^^^^^^^^^^ expected `&Option<ControlledRetirement<_>>`, found `&Option<ControlledRetirement<Fault>>`
238474-    |
238475-    = note: expected reference `&Option<ControlledRetirement<semio_framework_job::OriginalTurnFailure>>`
--
238498:error: could not compile `semio-plugin-guest-contract` (lib) due to 2 previous errors; 103 warnings emitted
238499-warning: build failed, waiting for other jobs to finish...
238500-[cargo:test] still running after 330 s
238501-[repo] still working after 10774 s; last phase started: source.served
238502-[repository:command] still running after 390 s
238503-[repo] still working after 500 s; last phase started: source.served
238504-[cargo:test] still running after 340 s
```

## Infrastructure
```
3630:warning: a `-j` argument was passed to Cargo but Cargo is also configured with an external jobserver in its environment, ignoring the `-j` parameter
122007:[unit-cache] Unit semio_s_artifact_bim_model_components needs more memory than this machine carries and no larger machine claimed it within 20 s (infrastructure deadline 30470 ms): it compiles here alone under the memory warden.
122009:[unit-cache] Unit semio_s_artifact_bim_model_components compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
126165:[unit-cache] Unit semio_s_artifact_bim_model_modify needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
126167:[unit-cache] Unit semio_s_artifact_bim_model_modify compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
132744:[unit-cache] Unit semio_s_artifact_bim_model_window_world needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
132746:[unit-cache] Unit semio_s_artifact_bim_model_window_world compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
132755:[unit-cache] Unit semio_s_artifact_bim_model_window_plan needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
132757:[unit-cache] Unit semio_s_artifact_bim_model_window_plan compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
132772:[unit-cache] Unit semio_s_artifact_bim_model_window_section needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
132774:[unit-cache] Unit semio_s_artifact_bim_model_window_section compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
132779:[unit-cache] Unit semio_s_artifact_bim_model_window_plan needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
132781:[unit-cache] Unit semio_s_artifact_bim_model_window_plan compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
132791:[unit-cache] Unit semio_s_artifact_bim_model_window_world needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
132793:[unit-cache] Unit semio_s_artifact_bim_model_window_world compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
132800:[unit-cache] Unit semio_s_artifact_bim_model_window_schedule needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
132802:[unit-cache] Unit semio_s_artifact_bim_model_window_schedule compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
144512:warning: a `-j` argument was passed to Cargo but Cargo is also configured with an external jobserver in its environment, ignoring the `-j` parameter
237285:[admission] unit semio_plugin_guest_contract is held back: the host warden is at level guard (5583 MB available, it needs about 459 MB); waited 0 s / Einheit semio_plugin_guest_contract wird zurückgehalten: der Host-Warden steht auf
```

## Failures
