# Playground session cut guard

Graph retry 20261227T013252318Z-38879-jbcjtu failed on missing 📸️cut-check.ts. Signed g1-m14 read 20261227T013332118Z-40265-e75h3c supplied the dependency-free helper SHA-256 9f34e5863edf4cfb794dc2a31167864c5fa737983e072e94a0ea33d7bf4092ac and its adjacent reader SHA-256 486a4867bc4042b162aa11fd7b7bca6ff1b08fa75c43ef038871f4342bb0bbe0, identical to the local reader. The helper appeared concurrently in the shared worktree before a create-only write (EEXIST); its current bytes match the signed helper, and this lane did not overwrite it.

Ticket test cut-session-guard.test.ts passed (20261227T013444380Z-42348-140slk): the guard accepts a held identical cut and refuses an initial scope mismatch, a change to any of its five identity fields, and cancellation. No native compiler was run on this lane.
