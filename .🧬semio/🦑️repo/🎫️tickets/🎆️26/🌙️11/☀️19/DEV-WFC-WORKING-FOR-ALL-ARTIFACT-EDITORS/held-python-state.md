# Held Python Machine State

The held child admission resolves the captured Python manifest and lock against the original workspace toolchain roots and refuses a missing interpreter. The parent-to-child environment projection preserves the declared machine-state variable. The retained 5b131f38a02b toolchain planner constructs its roots with `join(workspace, ...)`; the live planner uses the machine-state resolver. The held and live machine-state protocol and resolver match. Thus the retained planner selects the checkout cache even when the current machine uses an alternate state directory.

The issued-child integration test now exercises an alternate machine state. The repository test command captured source b78544e2cb5f but failed before execution because the closed cache ledger area budgets exceed the root budget. The child admission remains fail-closed.

## Alternate machine-state regression

The focused `repo test` route passed the issued-child integration with an alternate `SEMIO_MACHINE_STATE_DIRECTORY`: 1 test, 3 assertions, run `20261217T083606558Z-47464-qv7wgt`, snapshot `d984a2b83c38`. One unrelated remote-operation schema changed while it ran, so the result is bound to the snapshot. The test emitted a nonfatal `SIGKILL` send-failed notice during owned termination and exited 0. No fixture was changed.
