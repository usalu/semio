# Range Worker Cancellation Control

The guarded stage `🗑️generated/draw-cancel-worker-control.zip` adds a worker control branch for the original action envelope, a single per-reservation interrupt owner, and an active-capability guard for the mounted `treeRange` bit. The manager validates the original decoded app command, range arguments, document scope, client-bound reservation, activation, painted surface revision and action sequence. The worker control bypasses the action FIFO and sends no separate reply. Runtime construction supplies no native verifier, so both registration and the mounted bit remain disabled.

The matching `draw-cancel-worker-control-tests.zip` contains focused source fixtures and a neutral law. The exact archived manager and worker branch passed tests for disabled construction, exact ownership, foreign scope/client, stale and replayed sequences, one active owner, FIFO bypass and no control reply. These are mocked worker tests. A full TypeScript check and real native/browser cancellation remain pending.

The separately guarded action-dispatch stage in `🗑️generated/draw-cancel-action-guard.zip` refuses a direct internal `range-cancel` before native ingress. Its exact source passed the mocked direct-call refusal and prior cancellation cases.
