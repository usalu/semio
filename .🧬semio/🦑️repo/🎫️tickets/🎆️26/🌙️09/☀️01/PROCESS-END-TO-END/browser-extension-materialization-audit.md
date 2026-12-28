# Browser Process extension materialization audit

## Scope and evidence

This is a read-only source trace; it did not run a fresh browser, capture network requests, or establish that the generated catalog is the current Release cut. The available generated projection at `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json` names Process as a consumer of `process.machines` and all four concrete, metal, robotic, and wood extensions as providers, each with empty activation events. The generated playground row in `🎠️playgrounds.json` maps `process3d` to Process. Their authored components under `✏️s/🔌️plugins/🏭️process/🧩️extensions` declare static topic payloads, declarative execution, no apps or capabilities, and no activation events.

## Initial plan is eager for metadata, not necessarily cores

The shared `🧰️framework/🔨️modules/🎠️kernel/🗂️plugin-registry/🟦️.ts:26` expands a primary to all matching contributors that have no activation events. WGPU `🎯️targets/🧊️wgpu/🧩️plugin-modules/🟦️.ts:71` therefore includes the four when the projection and supplied module set above are used; `🎞️frame-worker/🔌️boot-and-plugins/🟦️.ts:196` prepares those handles before example activation at line 198. React `🏛️ShellHost/🛂️directory-route/🟠️shell-uri/🟦️.ts:112` uses the same expansion. This demonstrates eager descriptor selection, not an eager Wasm core request.

WGPU `🐚️plugin-bridge/🔌️plugin-module-loader/🟦️.ts:52` obtains the descriptor and builds and publishes the handle; its actor starts on demand. Descriptor acquisition calls the descriptor and component receipt sources, and the receipt reader fetches the receipt, not the Wasm core. React `🔌️PluginRuntime/🧩️module-loader/🟦️.ts:98,691` similarly reads a descriptor, builds the handle, and publishes it without opening an actor. Process can obtain the static machine catalogs from the published manifests.

## Activation boundary and limitation

The WGPU request actor `🐚️plugin-bridge/🔌️plugin-module-loader/📞️extension-and-request-actors/🟦️.ts:108` calls `registry.activate` only when an inbound extension invocation enters `invoke`; React similarly calls it for an opened app or inbound request. That is a concrete actor/core activation boundary, not evidence that opening Workshop invokes one. These four declarative components advertise no invokable capabilities or apps. No Process source request for `os.on-demand.request` or Workshop activation was found. The generic on-demand contract supports tag, event, node-kind, and explicit plugin requests, but its deferred candidate list requires nonempty activation events. With the projection above there is no Workshop event for those four, and opening Workshop does not by itself establish an actor/core request.

Example opening uses `openExampleAfterActivation` before renderer completion; it scans host-visible `documentJson` for node kinds. The checked-in Process examples describe inline `artifactJson` and have no declared extension requirements. This review found no source-level basis to claim an optional-core request occurs at that stage, but cannot prove a zero-request guarantee for a complete current session or every other host path. A fresh same-origin staged browser request gate through boot, example load, and Workshop opening is the required execution evidence. No changes were made to production or site files.
