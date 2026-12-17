# Mounted Export Runner Current Audit — December 13

Read-only inventory at approximately 21:00 UTC. No server, browser, cleanup or publication was started.

- `repo serve list` twice returned no managed serves.
- `repo fleet status` returned zero ready workers, five silent and three offline; host free 0.3 GiB against 13.5 GiB floor; Rust image 95% full. Fleet summary reported seven failed readers, so its worker summary is qualified.
- `repo cache status` measured Rust at 24.79 GiB in a 26 GiB image and host 22.48 GiB below its 22.75 GiB reserve.
- `repo remote-execution status` reported the configured endpoint unreachable with Unauthorized, execution false. `repo remote-execution workers` failed its lease SQLite create probe with 60,571,648 bytes free in that volume.
- The candidate and peer dependency archives exist in `🗑️generated/wgpu-mounted-draw-export-output-regression-dec13.zip` and `🗑️generated/wgpu-mounted-draw-export-output-regression-dec13-dependencies-peer.zip`. Their presence does not establish a matching published product.

The strict path still requires building and activating a publication from an owned source cut matching that candidate and its dependencies, then verifying component, source and all served core hashes before and after the mounted run. The previously documented `run-fresh-draw-browser.ts` pins publication and cores, and can use `DRAW_FRESH_EXISTING_HOST=1` only when a suitable host already exists. The cached b2f publication is mismatched according to [mounted large export recheck](mounted-large-export-recheck-dec13.md); stale-serving and that old publication cannot establish candidate correctness. No eligible host or source-matched publication was established in this audit. Restore sufficient safe capacity and an authorized build/host or eligible worker before executing the strict path.
