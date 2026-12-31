# Shared request activation source repair

The React and WGPU consumers both imported `🧑‍🎨engine/🧵️request-activation/🟦️.ts`, which was absent. Restored its shared request activation owner at that path. It starts one lazy activation, isolates individual aborts, cancels after the last observer leaves, waits for an abandoned attempt to settle before retry, and hands the exact activated actor to retirement. A caller waiting for an abandoned attempt can abort promptly. Activation failures permit retry.

`ActivationRegistry.cancel` can throw from `ShardClient.disposeActivation` (including native retirement pending and worker loss). The owner surfaces cancellation failures, prevents another activation while ownership is unresolved, and allows retirement to retry cancellation, including after the activation itself rejects. A late successful abandoned activation is disposed before a new attempt; a late success during retirement is handed to the caller for its cleanup.

The focused tests first failed on the missing source, then passed eight cases and 34 assertions via the repo tool bridge. Tests cover shared and independent callers, last-observer cancellation and late success, prompt abort while draining, failure retry, retirement handoff, and cancellation error/retry cases. The repo test-file run including an existing consumer test did not return after two minutes and was cancelled; it produced no result. Browser linking and production builds are verified separately by the coordinator.

Files: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧵️request-activation/🟦️.ts` and `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧵️request-activation/🧪️tests/🟦️.test.ts`.
