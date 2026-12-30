# Process descriptor regeneration investigation

Source inspected: managed snapshot /Users/ueli/.l/3f08/s/repo. No build, command execution, or service start was performed.

The narrow authoritative Release authoring entry point is:

`SEMIO_BUILD_MODE=release repo components describe process process-extension-concrete process-extension-metal process-extension-wood process-extension-robotic --profile release --facet model --snapshot-sources`

The Original invocation's build mode must match the explicit profile. The command plans selected component passes directly without the project graph. In contrast, `repo run workspace:components -- describe ...` is graph-managed and its target declares emitter, transpiler, browser support, flow generation and stdio composition dependencies. Model is the default facet; it avoids browser support in the describe entry point. The direct authoring command compiles actual component bytes and ensures a descriptor emitter; it is not a text rewrite. Warm cache reuse is possible but was not verified.

`describeComponentsV1` calls the managed driver with `describeMode: "write"` unconditionally for the admitted profile, with no preceding Release verify step. The normal component stage strict-decodes and verifies each emitted pair and identity, then `settleComponentDescriptorV1` replaces the live owner pair, rolling back the Pack replacement if the JSON rename fails. Fresh `--snapshot-sources` captures inputs while write authority and owner targets remain live. Release pipeline verification is a separate path. Prototype write is also an intended authoring mode, though equivalence with Release for these owners was not established.

Owner pairs, each `🔣️.json` and `🛂️.descriptor.semio`:

- `🌎️hub/🧩️compositions/🏭️process/🧩️component/`
- `✏️s/🔌️plugins/🏭️process/🧩️extensions/🧱️concrete/🧩️component/`
- `✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/🧩️component/`
- `✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/🧩️component/`
- `✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic/🧩️component/`

Each manifest identifies one component cdylib; no factory or shard declarations appeared in the Process plugin and hub Process Cargo/project manifests. Ordinary authoring uses per-owner publication; distinct prepared/retained factory paths require explicit claims and merge shard emissions. The component package targets publish build-owned deliverables, not tracked semantic pairs. Process capability recipe law reads extension checked-in JSON; bridge-hub fixtures read hub JSON. No separate checked-in producer was identified in the scoped source inspection.

Evidence: framework plugin build driver `🏗️build/🧩️driver-stages/🟦️.ts` (`describeComponentsV1`); `🏗️build/🧩️driver-stages/📸️plan/🧭️closure/🟦️.ts`; `🖨️describe/🧩️component-stage/🟦️.ts`; workspace `📋️project.json`; five component Cargo manifests. The live checkout's current graph query reported no sealed generation; no rebuild was started.

## Installed command confirmation, 17:50 UTC

Run `20261229T174721050Z-59427-lap42a` confirmed that the installed public command delegates to `repo run workspace:components --output=stream -- describe …`. The selection logic inside that target constructs its own component pass plan, but the installed command itself is graph-managed. The target declares the native descriptor emitter, native transpiler, browser support, Flow graph generation, stdio composition preparation and stdio catalog definition prerequisites. No managed graph-independent equivalent or receipt proving all six prerequisites fresh was established. The active authoring run uses the ordinary prerequisite graph.
