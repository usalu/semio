# React31 Preparation Observation

At the 2026-12-05 05:45 UTC sample, the scheduler-owned React31 process was running `dev playground generation3d react prototype --source-cut`. Its log showed repeated selected Cargo preparations under the exclusive repository preparation lease. The latest scoped update added `semio-framework-pack-json-core` and `semio-plugin-reactor-extension-ingress`, followed by fetch and a successful schema generation. The latest progress was a preparation state observation at operation 374,649.

The sampled log had not yet reported a captured or adopted source-cut digest, an immutable Cargo compilation, or a terminal failure. A source-cut request and a preparation lease alone do not prove a cut has been sealed. Continue the existing process and inspect its capture and admission records before inferring reuse or choosing recovery.

A later sample found the active process PID 40878 creating `.cache/s/.t40878-088ba172` and consuming CPU. This is physical candidate snapshot capture, not yet an issued cut or a completed preparation proof. Repeated two-package updates reported differing unchanged-dependency counts, consistent with scoped resolutions; their repetition alone does not establish a loop.

Capture then reported a file-identity change at `🏗️build/🚉️land/🎭️stage-run/🔒️lock/command.rs` and started attempt 2 of 5. A new `.cache/s/5a4ef69cbf21` directory exists, while PID 40878 began another candidate `.t40878-382093e8`; the directory's existence alone is not evidence that the prepared cut was admitted. No repair is supported by this single concurrent edit.

The physical snapshot receipt records digest `5a4ef69cbf21bd3c658b55ecfabf9bbc09cc1a54fc1ddd3855407d17e4ee18ea`, 177,000 files, and the original workspace. Its holder record names the still-live React31 PID 40878. This establishes physical snapshot retention; the log has not yet established a sealed preparation proof or immutable Cargo execution for that digest.

React31 subsequently entered `playground:overlay-preflight`. The prepared owner calls this only after sealing and requiring the prepared component-cut proof, so the proof passed at that point. The observed digest is the only snapshot holder for PID 40878, although the log does not explicitly print the proof's digest. The next declared stages are browser support, selected boot component builds, fonts and activation.

Overlay preflight completed, followed by the success message for selected-mode browser support. Preflight verifies the captured rows digest and checks each projected path and link, then walks the captured directories with cancellation and progress; it is a finite pass over the large captured tree. No immutable Cargo boot build or Store failure was logged at that sample.

The subsequent `[snapshot]` log explicitly selected `.cache/s/5a4ef69cbf21` and confirmed full digest `5a4ef69cbf21bd3c658b55ecfabf9bbc09cc1a54fc1ddd3855407d17e4ee18ea`. Descriptor-emitter prerequisite attempt `41994f22-c735-4d9f-b83e-2958b3ee283f` then started against the owned publication; no component compilation result was yet reported.

Emitter inspection found eight stale source inputs relative to the selected cut, first `🌱️value/🧬️retained-clone/🔗️source/🎟️admission/🦀️.rs`, and requested an emitter rebuild. The emitted scheduler source admission completed 1/1; at that point the renderer had not reported a boot component build. A concurrently observed live emitter Cargo process belonged to the separate WGPU run and does not establish React31's compiler source path.

React31 subsequently completed emitter source admission for 524 units and started Cargo PID 85971 under parent 40878. Its manifest and `.cargo/config.toml` both resolve under `.cache/s/5a4ef69cbf21`; its compiler lane is `qe86b74`. This establishes actual held-cut Cargo execution for the emitter prerequisite. The component boot pass has not yet been observed.

After compiler provenance and retained output capture, descriptor-emitter prerequisite `41994f22-c735-4d9f-b83e-2958b3ee283f` reported `complete` with result `built`. The process then began capturing a content-addressed emitter pin. The first boot component and its source identity were not yet observed.

The first boot run is `w3ihPJy`. Its recorded 1,080-unit graph names `semio-hub-flow-component` as the root, `wasm32-wasip2` as the target, and the selected `.cache/s/5a4ef69cbf21` source path. The emitter pin was captured and read before this run. The native broker granted three compiler cores; source admission was in progress at the sample, with no component result or cache reuse count yet.

Cargo PID 28579, child of React31 PID 40878, then started the Flow pass with both its Hub manifest and Cargo configuration under the selected snapshot, using compiler lane `p69b0af`. Its first native progress line reported 2 compiled and 12 reused units, with no component staged. This confirms actual snapshot-bound boot compilation; the initial count does not establish which cache supplied reuse.

A later sample showed 520 units compiled and 53 reused at 23.3 native minutes, with no component staged. Cargo remained live and the timeline showed intermittent rustc activity and broker freezes. The compiler-image soft guard repeatedly ran or waited for reclamation, but progress continued; no terminal disk-full error or final link had been reported. For comparison, the prior live Flow run `wnA7lMg` reported 4,311.7 seconds total, including 4,133.7 seconds compiling and 139 seconds in its tail. The current heartbeat does not isolate time spent compiling from overlapping pressure or reclamation waits.
