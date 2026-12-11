# BIM progress and development speed

December 9, 2026 at 3:15 p.m. Pacific

## Progress and delivery

The official native IFC4 harness is using its registered test path on the held `afbe79064724…` source. The build is compiling the Stdio binary registry and IFC4 dependencies. Cargo had been active for about 18 minutes at the latest live sample. The IFC4 positive case and IFC2x3 rejection case have yet to execute.

The browser lane is capturing a fresh full source tree under memory admission. A gate checks the repaired IFC and gbXML code and both ends of the Stdio executable-identity contract. The previous captures exposed real drift. One retained an obsolete Stdio API and failed compilation with E0599. The next had the correct API but lacked both exporter repairs and was cancelled. A capture-only attempt included both exporters but copied the obsolete assembly again, and the gate prevented it from supplying a compiler input. The next attempt restored the assembly and verified all four live hashes, then stopped because an unrelated Energy fixture disappeared during enumeration. A fresh capture is running with the same four-pin gate. The full capture must pass before publishing the replacement WASI component.

After publication, run the nine browser phases for gbXML, IFC, GLB, SVG, BCF, PDF, House Viewer, Office and edited Demo. Full acceptance also needs all six registered Stdio cases and a visible WGPU House World and Plan with close and reopen. Earlier browser runs exercised portions of this on older source. Those results are diagnostics, and current-source evidence is still required.

There is no defensible end-to-end finish time. The next result is the native harness verdict or browser source seal, whichever arrives first. For planning, a measured prior full browser component build took 132 minutes and 45 seconds. Reuse could shorten the next build substantially. A similarly cold remaining build would add roughly two hours by itself, and the native and visible acceptance paths still have dependencies.

## Problems and fixes

- IFC and gbXML child scopes closed with an invalid receipt. The source fixes pass the fresh receipt from the caller and add regression coverage. Current-source acceptance remains pending.
- Stdio used a removed executable-identity constructor. Named identities now match the framework interface in the repaired files. The browser build exposed that replica writes can reinstate older bytes after a repair, so the launch now gates on a full immutable source cut with explicit witnesses. This validates BIM inputs for the run. Repository-wide stale-write prevention remains open.
- macOS application-memory exhaustion coincided with recursively spawned UI builds. The recorded tree had 388 descendants and about 23.5 GiB aggregate RSS on a 16 GiB host, with about 13.4 GiB swap. Cycle and ancestry guards were deployed and browser diagnostic output bounded. The current native operation explicitly disables incremental output, and a sampled compiler confirmed that setting. Mixed-generation Warden integration and fleet-wide policy rollout still require verification.
- Disk pressure came from the Rust build image independently of host free space. Lease-aware cache collection earlier recovered about 10.3 GiB by removing an abandoned failed lane. An active lane remains protected. The repo MCP launcher currently cannot find its executable, so registered work is continuing through the verified installed repo CLI.

## Resources

The latest local Warden sample was calm with normal pressure, 6,682 MB available, about 1,263 MB swap allocated, and zero active swap-out. The 10-core host reported load around 12 on a neighboring sample. The IFC4 build and browser source work overlap with lightweight Terra audits, and further compilation remains subject to memory and disk admission. The most recent full native remote offer was declined because the sealed implementation did not match. The registered run fell back locally. Prior work reused 166 fleet compile units. Both facts matter when evaluating how much of the fleet is actually usable.

## Long-term priorities

1. Make source and toolchain identity part of a single immutable work request. Enforce compare-and-swap on claimed live edits, resolve conflicting generations before capture, and make the browser, native and fleet paths consume the same verified manifest. Measure restart minutes and the rate of builds rejected for input drift. Two browser attempts were already lost to different reversions.
2. Schedule measured, dependency-closure work against CPU, memory, swap and the actual output volume. Keep foreground interactive actions responsive, reject recursive grants, and admit compilation only where the matching sealed implementation and cache are ready. Keep native fallback automatic. The prior House foreground admission wait exceeded 65 minutes. A 32 GiB build image also exhausted space when the host still had about 30 GiB free.
3. Shorten the change-to-test loop. Cache compilation per real dependency closure, make the smallest registered Rust harness the first feedback lane, split the oversized IFC4 catalog compile unit after parity and real benchmark validation, and run unrelated browser exports independently once a matching component publishes. One native path recorded 628 compiler starts before tests. The IFC4 catalog unit alone peaked near 3.3 GiB. Keep a fresh full acceptance run after the focused checks.

Additional measurements and already-tested broker changes are in [the development speed audit](codex-2026-12-09-speed-priorities.md).
