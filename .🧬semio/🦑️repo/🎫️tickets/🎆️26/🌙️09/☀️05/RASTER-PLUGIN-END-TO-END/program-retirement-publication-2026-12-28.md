# Program retirement publication

The real close hook accepted a retirement lease with a synchronous publication callback and then discarded that callback. The production plugin reload caller uses it to publish the staged replacement and update the live plugin handle. It could therefore destroy the old Raster instance while the reload still considered the successor uncommitted.

The hook now invokes publication exactly once while the captured owners are still admitted and sealed, before detaching or destroying either predecessor. A synchronous publication error releases the admission and leaves those instances available. Stale admission skips publication and retirement. Successful publication can update application ownership before cleanup proceeds, and the cleanup remains tracked.

The actual mounted close hook failed both successful publication order and publication refusal in red run `20261228T152621276Z-72705-k0lnwy`. The neutral trace drives publication, publication failure and stale-owner cases. XState independently checks the terminal phase. All 34 mounted retirement and plugin lifecycle tests passed in live `20261228T152658502Z-73485-sf2576` and private successor `20261228T152746865Z-74412-37donq`. The successor's callback fixture was aligned with its already existing runtime signature and persistence port.

The restored callback fixes active plugin replacement. Ordinary File New and file-open supersede still need an authoritative document-revision fence through their independent session publication path. See [static supersede publication seam](static-supersede-publication-seam-2026-12-28.md).
