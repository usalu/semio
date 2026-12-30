# Paint custody and pending preview

Held Paint input now captures surface and pane identity, composite target, view mode and active state; delivery drops when the owner changes. The existing shell/window-scoped pending import store now exports its actual target context and a Paint preview projected using the observed camera. Transfer progress and cancellation remain attached to the original owner. The visual stand-in yields when a new layer appears.

Focused live jsdom receipt 20261228T091031512Z-67133-cqib10 passed 23 tests, including the eight changed navigator-owner cases and the new target-scoped preview, landing and cancellation case. No native build was run.
