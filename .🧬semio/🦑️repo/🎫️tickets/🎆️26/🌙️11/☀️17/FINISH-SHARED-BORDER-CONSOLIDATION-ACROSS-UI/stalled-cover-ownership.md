# Scoped stalled-program cover

The stalled-program modal previously observed every process-wide command lane and latched once shown. A stall in one editor could cover another shell, and a lane that resumed or settled still left the first editor blocked until reload. The cover now observes only the shown document’s exact actor (the same pluginId#instanceId identity used by the React runtime) and follows its current stalled state. Changing or retiring the actor immediately hides its prior cover.

Mounted React/jsdom tests use two sibling covers and the real command-stall watch with a language-neutral timing and actor fixture. They reproduce the original failure, verify that only the matching actor is covered, verify owner change, renewed progress and settlement remove the modal, and use Testing Library role queries as the independent DOM oracle: 2 tests, 9 assertions pass. Existing static accessibility and watch tests also pass: 2 tests, 24 assertions; their label assertion now parses the shared-border markup semantically. Focused TypeScript over four sources reports zero diagnostics. The complete OS shell was not booted.

An independent starting-cover race was noticed: a pending recovery may overwrite the cancelling status after cancellation. That file was held by another worker and was not edited; the coordinator was informed.
