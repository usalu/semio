# Capacity recovery during the House build

The native House runtime remained live and advanced to 173 compiled units at 03:45:49 UTC. The prior browser process had already ended with exit 2 before admission. Its verified source hold still runs under PID 57146.

Two redundant read probes used the graph-backed `repo exec` path at 03:38. Each acquired a 512 MiB command grant and then waited on the same graph compilation plan, which needed a minimum of 2,622 MiB. The actual work was a local run-log and host-status read, already completed through `repo tools exec --light`.

Run `20261210T034538879Z-51905-jjkdt9` checked both full parent chains, exact operation markers, and recorded run identities before sending SIGTERM only to their owned door processes. Post-check `20261210T034549913Z-52110-424dtb` confirmed both commands ended with 143 and reported lease release. Both grants and the graph waiter disappeared from the capacity ledger. No native build, active source hold, cache uploader, or unrelated process was signalled. For future lightweight status work, use the tool wrapper with `--light` or the read-only status endpoint directly.

RAM pressure stayed normal and swap-out was zero. The measured reachable headroom after cancellation was still 1,321 MiB, below the browser's 2,048 MiB request, so the browser was not restarted. This is a measurement of one sample.

A lightweight read-only fleet operation on apparently ready `g1-m17` failed before admission in `20261210T034610811Z-52384-ymedzr`: scheduler status was unavailable. The production source-bound fleet test failure modes and issuer constraints are documented separately in [the fleet preflight](stdio-fleet-native-source-0400.md). Local managed execution remains the available path.

## 03:49 UTC verification

The same native House run progressed to 318 compiled units in `20261210T034916265Z-55659-rgts73`. The process tree still contained a running Rust compiler under the tracked Cargo run. No structured compiler error was seen in the bounded current log check. The app has not launched.

The browser source hold remained live and the admission snapshot `20261210T034723425Z-53727-2tuuh6` still reported only 1,184 MiB reachable against the browser's 2,048 MiB request, with normal pressure and zero swap-out.

The refusal message's claimed "other applications" figure is derived from total minus floor minus policy-limited reach. The current native queue computes reach as the smaller of physically reclaimable headroom and the managed budget cap. The message therefore folds unavailable policy capacity into the foreign value. This explains why the message cannot support attributing 12,086 MiB to other processes. The arithmetic and relevant TypeScript catalogue wording are being audited against the same case, with admission unchanged.

## 04:01 UTC admission and disk sampling

The live House run advanced to 640 compiled and 291 fleet-reused units. The compiler process was seen working from the Hub manifest in the held native cut, with no GUI launch yet. The same browser retry owner continued measuring physical admission, recording 2 MiB immediate room and 1,672 MiB reachable in `20261210T040136715Z-70178-njlvqs`.

At the preceding disk sample `20261210T035958785Z-68312-0h3unt`, the shared Rust/components volume had 11.59 GiB free, the browser artifact tools volume 2.45 GiB free and the host volume 22.21 GiB free. The compiler's work volume is separate from the browser artifact tools. These measurements establish current free bytes, with no disk admission failure in the examined run. The largest content-store pin remains owned by a live uploader and is protected. No cleanup was run on these volumes.

A separate [release compiler packet audit](release-compiler-packet-custody.md) tested a prospective bounded identity contract and confirmed that the ordinary release's observation hash is a commitment. The functional registered replay can proceed using the normal frozen release and two real test-file outcomes. Publishing a portable observation packet is a separate durability improvement.

## 04:04 UTC compiler broker

The native build reached 689 compiled units and 291 fleet reuses in `20261210T040358963Z-72822-pgc8ld`. Its managed memory grant grew to 3,355 MiB for `semio_plugin_actor_input_decoder`, while the browser watcher's immediate room was 151 MiB against its 2,048 MiB request.

The native progress field `frozen` comes from the build-specific admission broker. In the retained source its state derives from charged Rust compiler memory versus the current broker budget or elevated swap-out, using resume hysteresis. It controls admission of additional compiler units. It is not a macOS application-pause event. The current build simultaneously reports one active compiler and increasing completed units. No application pause was observed in these samples.

A scratch check of the actual Darwin file lock serialized two competing stale-owner recoveries. It advances the disk-monitor safety work but does not deploy authority migration. See [the physical epoch test](warden-physical-epoch-execution.md).

## 04:06 UTC actor decoder

The 689-unit count held during the `semio_plugin_actor_input_decoder` compile, then advanced to 690 as the same Cargo process moved to `semio_plugin_actor_input_wire`. This was verified from the live compiler's crate name and the held Hub manifest in `20261210T040559748Z-74438-rltbfw`. The transient hold did not require a restart. The decoder owns one 689-byte Rust source with nine lines, measured separately in `20261210T040448434Z-73580-t1v0kv`. Unlike the earlier IFC facade incident, its package points at a directory with no unrelated Rust source subtree. Future compile estimates should distinguish a tiny wrapper around a costlier typed dependency from an overly broad input scan and use same-toolchain unit history where available.

The capacity watcher remained below the browser's immediate threshold. The [gated disk scratch integration](warden-gated-disk-execution.md) exercised the real kernel-backed lock and actual read-only disk observations in a candidate child while keeping owner and epoch state isolated from the running Warden.

## 04:08 UTC monitor ownership

The live monitor is now publishing both RAM and disk state under PID 60024 and birth 1796874779876. This is independently confirmed by the current owner lock, fresh on-disk samples, the installed capacity status, and MCP capacity status. The change supersedes the earlier missing-disk observation. It was observed without a manual daemon restart by this task. RAM was calm with no hold or swap-out. The disk monitor is enforcing at its soft watermark and recognizes five mounted work images. See [runtime ownership evidence](warden-disk-status-0407.md).

The latest reclaim did not free space, and the reclaim log shows an incremental session and four Rust lanes protected by active holds. One preceding futile pass reported 16.59 MiB, insufficient to clear the watermark. These results do not authorize reclaiming active inputs or cache lanes.

The native House compile reached 721 units built and 291 reused with the Stdio artifact editor binary compiling. The browser retry remains below the required immediate headroom. There is still no visible native model or browser publication result.

## 04:13 UTC native launch sequence

The live Cargo process was confirmed in `20261210T041115191Z-80760-u66sbd` as `build -p semio-hub-bim-component --profile prototype`, with the manifest inside held cut `00ca4b76b6b5`. It builds the BIM dynamic library. The Stdio binary-format editor and registry in its dependencies are library targets, verified in `20261210T041100346Z-80465-cn3cml`.

The pinned playground implementation `runNativePlayground` compiles the model component, publishes the native runtime bundle, then builds the selected native host before invoking its launch script. The pinned BIM catalogue package declares no custom native host, so that later step uses the standard `semio-wgpu-native` executable. No matching warm executable is assumed.

At `20261210T041319341Z-83202-e7qv8v` the guest remained active at 761 compiled and 291 fleet-reused units, with zero components staged. The browser watcher continued to read admission and did not launch its separate compiler.

## 04:18 UTC component

The same native guest compile reached 782 compiled units and 291 fleet reuses. Rustc was running `semio_s_artifact_bim_model_snapshot` from the exact Hub build after receiving a 307 MiB grant increase. The browser watcher reached 6,523 MiB estimated after managed work ends but had only 794 MiB immediately admissible. It continues waiting for 2,048 MiB immediate room.

The TXT crate with the `-tests` suffix supplies production codecs and registration through the ordinary TXT facade. The current unit graph confirms two dependency paths from CSV snapshot to that facade. A one-edge removal would leave the other path and cannot establish a valid setup speed improvement. Historical equivalent Wasm unit measurements show 1.66–1.93 GB RSS and about 96–101 seconds; those are samples from earlier runs and not the current unit's measured peak.

## 04:24 UTC component unit graph

The native component compile passed 800 broker completions with 291 fleet-cache reuses. The actual held-cut Cargo graph has 1,186 rows. Its current Cargo output has 707 matching distinct artifact keys for the shared package, target kind, feature list and common profile fields. This is a separate observation scope from the broker counters and should not be mixed with them to calculate a percent complete. The graph's `semio_hub_bim_component` root has no emitted artifact yet, and Cargo has not emitted its terminal build verdict. Live evidence `20261210T042443373Z-1617-4jd8ez`.

The browser watcher remains below 2,048 MiB immediate room and the separately verified source stays held. The exact staged disk-relief regression was also independently exercised with Bun against the unmodified and candidate source, keeping the live monitor untouched. See [the normal-test evidence](disk-relief-normal-test-execution.md).
