# Staged mount roster response

`bim-stage-mount-roster-wire.ts` pins the roster review and stages six Worker source objects. It adds a strictly parsed response carrying the complete scope, client, generation, and transition, with either `roster-not-ready` or `owner-invalid`. Only typed admission errors from the still-current reservation are emitted. Unknown errors and invalid kinds remain unconfirmed; they are not misreported as owner retirement. The existing route remains disabled.

The response is not yet consumed by the browser. The browser must accept it only from the sending Worker and only for the exact pending scope, client, generation, and transition, while the activation remains current; retry must be bounded and cancellable. The stage does not prove a shared roster ordering, close fencing, or session sequencing, and does not provide an end-to-end authentication guarantee. It must not be enabled without those and the other prerequisites in the roster review.

The test initially failed because the stage did not exist. After staging, the targeted Bun test passed two tests and ten assertions: strict rejection parsing, malformed values, the disabled guard, and the current-reservation/error guards. The route assertions inspect staged source rather than executing the full Worker; no third-party oracle or language-agnostic fixture has been added. No live source changed.
