# Existing browser editor artifacts

The generated playground catalog declares Flow as s.flow.flow@1/*#editor, with the note guest and React port 6016. No declared playground React or WGPU port responded on localhost during this check.

The products store has a Flow release-mode browser package at .cache/b/p/m/browser/release/flow, with flow_core.js, flow_core_bg.wasm, browser and host adapters and an artifact receipt. Its package declares release mode and the Flow Rust source owner. This is the Flow runtime, not the editor application or a complete site. The selected-mode consumer requires an owned package and matching mode; this package cannot satisfy the independently running prototype launch. The package receipt examined here does not establish that its source digest matches the current live source.

The release products store contains only shooting under browser/release/modules and browser/release/sessions; it has no Flow or note browser module or Flow session. The only static-sites entry is shooting/session, containing generated session metadata rather than a built index.html and assets. The workspace Flow bindings directory contains only package.json, and the workspace dev generated playground session is absent. Thus no validated complete release Flow site or source-matched Flow component and session was found for managed Vite to consume without generating/staging further artifacts. No alternate server or compiler was started and no ownership checks were bypassed.

The earlier dock-story-runtime.cjs mounts the actual shared Layout story and measures its borders without a compiled editor, but is not a Flow editor smoke test.
