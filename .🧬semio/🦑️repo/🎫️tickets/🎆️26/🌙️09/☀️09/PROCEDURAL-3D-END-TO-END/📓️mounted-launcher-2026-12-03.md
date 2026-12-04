# Mounted Acceptance Launcher

After all thirteen components and the renderer publication are current, run from the workspace root under the caller's existing managed capacity grant:

```sh
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/🔍️mounted-acceptance.ts'
```

The optional first argument sets a bounded deadline in seconds per renderer, from 1 to 21600; the default is 10800. The launcher creates unique exclusive run logs under `🗑️generated`, then runs React and WGPU sequentially, with the canonical root routes. React uses the same resolved agent-session address and owner as its launched server, the live source cut, both existing watchers and their transfer check. WGPU selects the sole listener only if its process is a descendant of the pinned fresh launch and its creation time is fresh, runs the issued current-renderer witness with the same run ID, and invokes the existing watcher. It checks ownership again around the witness and watcher. Every active watcher or witness monitors the specific launched server: its exit or spawn error aborts the waiting check and triggers bounded cleanup. The caller's admission is inherited; no additional capacity reservation is requested. Inherited probe, diagnostic, catalog, port, data, composition and hub overrides are removed; `S_LOCAL_ONLY=1` selects the declared local-only mode and the server chooses its canonical private data. Cleanup shares one bounded operation across cancellation and normal exit, asks the repository owned-child utility to terminate the tree, and waits for the child and observed POSIX descendants to exit before starting WGPU. Cleanup failure prevents the next phase.

The fresh-run process binding is sampled, not continuous. A transient listener or source replacement between observations remains outside this proof. If process identity, ancestry, listener inspection, or the issued compiler-store capability is unavailable, the run refuses acceptance. WGPU uses the declared catalog port; Unix listener discovery needs `lsof`, and Windows needs `Get-NetTCPConnection`. Windows cleanup relies on the repository's `taskkill` tree adapter and direct-child exit; it cannot independently enumerate descendants. A process that escapes or is orphaned before the cleanup snapshot is outside the snapshot proof. The process-tree and listener adapters were not tested on Linux or Windows here. The launcher has not been exercised against a real mounted application; a successful synthetic test is not mounted acceptance.

Focused policy verification:

```sh
repo tools exec --light bun -- test './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/🔍️mounted-launch-policy.test.mjs' './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/🔍️mounted-cleanup.test.ts'
```

Five tests passed, including an independent SQLite recursive ownership oracle, inherited-environment isolation, lightweight child shutdown with shared cancellation, a disposable-server exit that stopped its waiting checker while another child remained live, and a server spawn-error case. A prior test attempt was interrupted after its runner was observed stopped; the subsequent complete run passed without changing memory guards. Bun TypeScript transpilation of the launcher and cleanup helper passed. No build, browser or large capacity grant was started.
