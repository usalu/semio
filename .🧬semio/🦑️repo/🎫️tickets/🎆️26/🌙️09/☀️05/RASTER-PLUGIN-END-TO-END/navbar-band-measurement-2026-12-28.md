# Navbar band geometry coalescing

The R10 packed profile attributed 7.882 seconds to NavbarBand geometry reads. The prior effect rebuilt its ResizeObserver whenever panel-box arrays changed, synchronously measured after every subtree mutation and scroll, and disconnected and re-observed all children.

The live Navbar retains its initial synchronous placement and uses one observer for its lifetime. Resize, scroll, subtree membership/text and panel-box updates request one next-frame measurement; the observed child and centered element set is updated by difference. Cleanup cancels queued work. The mounted React/jsdom test was red before the change (57 geometry reads versus 3 initial reads during six notification rounds), then passed; it checks exact initial centering using a 400/60/100 px geometry, coalescing, newly added child observation and cleanup (`20261228T082544874Z-81763-uix78p`).

The test uses DOM geometry and observer doubles, so real browser panel occlusion, accessibility and performance remain to be verified on a rebuilt pack. No bundle synchronization or heavy build was run.

## Panel-only occupancy update

The mounted test now mocks only the panel-box hook and changes a top-right occupied span from none to [300,400] while keeping the child list unchanged. It asserts no immediate geometry reads, exactly one scheduled frame and one geometry pass, and the correct remaining [60,300] band and 90 px center offset. Run `20261228T082820576Z-86386-c52hap` passed. No product change, bundle sync, build or browser run was needed for this extension.
