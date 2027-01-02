# WGPU action import audit

Read-only source inspection. The recorded audit has nine WGPU unresolved import occurrences (plus three NodeGraph flow-tidy occurrences), referring to six missing target files: `🐚️plugin-bridge/📥️natural-action-lane/{📡️ingress.ts,⚙️driver.ts,🟦️.ts,📤️sender.ts,📜️capability.ts}` and `🐚️plugin-bridge/📥️natural-action-range/🟦️.ts`. Both directories are currently absent. A name search through the non-hidden framework and s workspace found no similarly named directories. A symbol search through OS module TypeScript found these symbols only in the consuming imports and uses, no definitions; relocation is therefore not established. This is consistent with missing or still-in-flight peer work, not evidence that import paths alone can safely be adjusted.

The WGPU frame worker statically imports the plugin loader and shard calls in `🎯️targets/🧊️wgpu/🎞️frame-worker/🟦️.ts:11–13`; its boot module also imports both. Those import chains reach the missing lane. Frame-worker bindings and segmented download statically import the plugin bridge root, which reaches the missing range. WGPU browser host names that frame worker at `🌐️browser-host/🟦️.ts:56`. Thus the WGPU browser route reaches them before runtime action selection. The canonical glTF candidate script uses the React renderer; this inspection does not establish that its React-only Vite graph reaches these WGPU modules. File presence or source import alone is not a build verdict.

No build, fix, or source modification was performed.

## Renderer tests and contribution entry probe

The isolated mounted World3d surface suite passed all 29 tests. The combined run evaluated the inbound-request module and still failed on the missing natural-action ingress after the separate Flow tidy repair. A literal relative-import scan found 4,444 imports in roughly 1,260 renderer sources and only the nine references to the missing WebGPU modules after the repair.

The ticket's Bun browser workspace probe reads the glTF contribution's declared browser entry. It bundled 240 workspace sources with zero NodeGraph or WebGPU sources (run `20270101T050903583Z-10419-qggdmt`). The probe leaves CSS, virtual modules and third-party packages to their actual pipeline. The canonical Vite aliases and generated inputs require separate coverage to establish the packed graph.
