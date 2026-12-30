# Template drag ghost ownership

The template drag session imported a missing global ghost bridge. Its live start is owned by Tree, which already invokes the enclosing ghost provider with the source DOM target for native and pointer palette drags, and ends it on release or cancellation. The obsolete duplicate global calls were removed; Canvas still retires the drag session on drop.

A focused DOM test passed for native drag end, pointer cancellation, independent providers, restored hit testing, a palette outside any provider, and a direct session without ghosting. The test uses jsdom; actual browser linkage is a separate check.
