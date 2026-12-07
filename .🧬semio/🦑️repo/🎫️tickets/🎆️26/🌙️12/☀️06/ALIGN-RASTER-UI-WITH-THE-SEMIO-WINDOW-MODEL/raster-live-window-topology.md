# Raster Live Window Topology

`ViewModel.window_instances` is documented as the live open set (`🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs:110`), but neither host currently guarantees that: WGPU `session_window_instances` starts from every declared app kind and appends dock splits (`🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/🧩️session-and-topology/🦀️.rs:483`); React `sessionWindowInstances` does the same (`🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts:418`). Thus Raster cannot distinguish a closed base Composite from an open one using this field.

Existing host-owned live topology sources are WGPU `dock.window_instances()` and React `mountedWindowIdsRef`, computed using `windowLayoutWindowIdsV1(effectiveModeLayout)` (`🏛️ShellHost/📋️panel-hosting/🟢️effective-mode-layout/🟦️.tsx:19`). React maps extra IDs to kinds at `🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️focus-window/🟦️.ts:31`. Both action and refresh guest contexts must receive the same live topology; the Navigator cannot safely fix this locally from existing view data.

WGPU deliberately seeded declared base kinds to avoid a `setContributions` failure when focus named a kind absent from the active mode layout (session-and-topology lines 470–482). A live-roster correction must also sanitize/seed focused and scoped window context and cover pre-layout bootstrap, rather than blindly replacing the helper everywhere. An alternative is an explicitly separate live-topology view field while retaining the existing declared roster for boot, with schemas and both hosts updated consistently. Test closed base plus surviving split, no Composite, and mode/bootstrap transitions in both hosts.

Read-only source inspection; no tests run.
