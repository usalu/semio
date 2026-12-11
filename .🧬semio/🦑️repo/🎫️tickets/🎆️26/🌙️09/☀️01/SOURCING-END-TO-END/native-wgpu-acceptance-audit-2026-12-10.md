# Native and WGPU Acceptance Audit

## Supported routes and evidence

The Sourcing dev variant is `✏️s/🧑‍💻dev/🎭️variants/🪵️sourcing/`; its schema owns the Vite config and browser entry. The recorded generated React prototype entrypoint is `repo run @semio-tech/framework-os-dev:serve-sourcing-react-prototype` (port 6081), with the corresponding WGPU variant on port 6181. See `🚀️launch-path-2026-11.md` and `audit-2026-11-27.md`. The retained-source implementation (`sourcing-retained-route-implementation.md`) explicitly covers React prototype and retains its WGPU and native restrictions; its passing route fixture is not a WGPU or native UI acceptance result. Recheck the current generated target before invoking it.

The independently recorded historical React/browser acceptance on a native-built Wasm host is `🏁️final-summary-2026-11-28.md`: all journeys in English and German after staging the four components. `✅️end-to-end-checklist.md` separately records 17/17 for each locale on November 25. These are historical source and artifact cuts, not proof of today's source. The later November 29 regression report records mixed staging and outstanding native tests; `verification-readiness-2026-12-01.md` explicitly says WGPU needs a rebuilt renderer and current-tree rerun. No current-cut native WGPU interactive acceptance was established in this audit. Native Wasm compilation is not the same as native WGPU shell acceptance.

## Immediately safe checks and gaps

`journey-surfaces.ts` has a desktop/tablet/mobile width and horizontal-overflow assertion at lines 672 onward (1280×800, 768×1024, 390×844, 1800×1100). It requires a verified live compatible React instance; it is a resized desktop browser, not a physical mobile device or touch test. Inspecting its source or dry-running repository test routing is safe without starting an expensive build. If the running managed owner publishes a verified exact-cut URL, run that journey in both locales against that URL and preserve the source/artifact association.

This Mac can locally inspect platform-neutral schema, target routing and fixture checks, but cannot independently establish native Windows or Linux behavior. Platform-specific builds and UI interaction need managed compatible hosts with platform evidence; an offline metadata or route fixture alone is not cross-platform execution. No new build, browser journey, or platform check was run for this audit.
