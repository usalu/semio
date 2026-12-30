# Cancelled geometry and ordinary redraw

The active geometry cache previously prepared requested geometry before checking whether the caller had stopped it. A redraw in an unchanged selection could perform synchronous preparation even after cancellation. Now an urgent change of the selected key keeps its existing resume behavior, then the cache checks the stopped state before preparing or prioritizing. A passive draw on the stopped key leaves the original queued work stopped. An explicit resume permits preparation again.

The five-step neutral fixture covers request, cancel, redraw, resume, and redraw. Its independent SQLite calculation agrees with each expected state. The registered Rust law drives the actual geometry cache from the same fixture. Rust syntax and all 41 Sourcing library source envelopes pass. The native law and live preview repro remain pending, so this does not establish a resolution of every intermittent S26 cancellation observed by the earlier chat.
