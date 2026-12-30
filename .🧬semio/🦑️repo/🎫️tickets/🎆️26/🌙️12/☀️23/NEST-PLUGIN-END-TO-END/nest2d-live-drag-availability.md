# 2D live waiting-item drag availability

The parts table previously calculated drag availability and the selected exact waiting copy from authored placements only, while CanvasDrop had been updated to consider the visible solver preview. It could therefore offer a row or copy that drop would refuse. The table now computes occupied identities and manual availability from the visible merged layout. A stale solver row for a pinned authored copy no longer moves that copy's counted stock sheet; this matches scene preview policy.

A neutral fixture and Rust unit test cover a solver-only copy, exact waiting selection, pinned stale preview and used stock counts. A standalone Rust harness ran the actual extracted inventory projection with typed stand-ins and passed these cases. Full crate, actual table event payload, drag/drop, mounted UI and solver tests were not run while the native build lane was occupied. Harness source remains in the ticket and its generated binary was removed.
