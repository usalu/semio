# Draw build route recheck, 13 December

Read-only inspection found no demonstrated supported, authorized, source-coherent signed Draw guest or linked WGPU Cargo route. The previous [WGPU verification](draw-wgpu-group-compositor-verification-dec13.md) and [storage and fleet recheck](end-to-end-storage-fleet-recheck-dec13.md) remain bounded evidence; neither establishes a current signed guest or linked renderer. No new source receipt or source-matched final artifact was established in this recheck.

At 1797128673336 ms, fleet worker records counted 0 ready, 0 idle, 1 working, 13 silent, 4 offline and 1 absent. These records include stale samples, and do not prove any silent worker can accept the task. The fleet scheduler section returned HTTP 401. Remote execution remains configured from fleet facts generation 13, but its capabilities and execution probes failed with Unauthorized; it is not an established admitted route. Host g1-m10 is durably retired and was not considered.

Local capacity reported enforced hard disk pressure: 586,326,016 bytes free on the host against a 14,495,514,624-byte hard floor, with Rust and products images each reporting zero free bytes. Fleet storage independently reported 587,108,352 host-free bytes and the same floor; the Rust partition was 95.35% used. Figures are point-in-time samples. The capacity manager was already attempting background recovery; this audit initiated no cleanup.

Read-only repo preflight refused three project manifests as unreadable JSON: framework 2d, pixels and canvas Rust project manifests. Repo show projects also refused because no serving copy of a sealed generation was published. These are additional independent blockers to confirming the current build graph; this check did not edit the manifests or rebuild the graph.

No compilation, credential change, gate bypass, cleanup, mount change or source change was initiated. A supported route still needs restored admitted storage or an authenticated available worker, a coherent held source cut with exact receipts, a signed guest and linked WGPU renderer, and mounted end-to-end verification.
