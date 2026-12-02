# Slot-Eligible FIFO

A compile ticket records its slot count in the shared ticket schema. For each prospective slot, a waiter yields to all earlier live tickets whose count includes that index; a non-queued caller yields to every live eligible ticket. Each slot still uses its exclusive atomic claim, followed by a fresh ticket scan; a newly visible earlier eligible ticket makes the claimant release the slot. Unknown, incomplete, malformed or unreadable tickets reserve every slot until removed or reaped; stale reaping, cancellation, and deadlines retain their existing mechanisms.

The language-neutral fixture models earlier prefix lengths and held indices; SQLite independently selects the lowest permissible slot. The regression failed before the change and passed afterwards. The pinned Bun ticket suite passed 6 tests and 11 assertions, including one-slot head versus a ten-slot waiter, malformed tickets, arrival ordering, stale-tail reaping and cancellation. Adjacent alone, wedge, recheck and slot-deadline suites passed 20 tests and 359 assertions. These are isolated stub tests; no live process was stopped.

Running or already sealed wrappers continue their pinned old implementation. Newly issued wrappers need a fresh implementation pin to use this change; older live count-less ticket records conservatively block all indices until they leave or are reaped. This does not bypass CPU or memory admission.

After the final post-claim ticket scan was added, a combined run of the five suites passed all 26 tests and 370 assertions under the pinned Bun binary.
