# Renderer checkpoint observation linkage

Restored the missing renderer checkpoint module. It captures the current mounted actor, matching document scope, client and surface, worker, verified session authority and user, and surface revision; sends the existing worker capability through its query mailbox; rechecks ownership on completion; and accepts only bounded, exact-scope checkpoint evidence. The worker remains responsible for authenticated checkpoint selection, frontier and digest validation.

The schema-backed neutral fixture uses Ajv as an independent validator. Focused Bun tests cover a valid result, mismatched response owner, extra evidence fields and late retirement, worker replacement and authorization-generation change: `20270101T163343688Z-64323-7qr0t3`, 2 tests passed. The real Draw authored linkage passed for 2,375 modules: `20270101T163306147Z-53337-dpylck`. The focused test uses a mock mailbox; it does not prove a live mounted hub integration. No native build ran.
