# Dashboard Launch Recovery

The dashboard used to keep only a session identifier after queuing a launch to its transport. If a disconnect discarded the queued bytes, the full attach replay omitted the session and the dashboard marked it interrupted. The actual command and its original inputs were lost.

The dashboard now keeps the bounded original launch intent until the daemon reports its session or error. The daemon issues an epoch to an attached view and advances that epoch’s sequence before attempting a launch. When the same view reconnects, it waits for full attach replay before sending a missing launch again with the original session identifier, arguments and receipt. The daemon rejects receipts that have already been consumed, have expired or belong to an unknown epoch or another view. It holds at most 64 detached epochs for up to 10 seconds. A daemon restart leaves the old epoch unknown and an unrecoverable launch is shown as interrupted.

Pressing Stop during an unconfirmed offline launch withdraws the retry. If the daemon already admitted the task, the restored view can show its actual state and the developer can stop the resulting process using its confirmed identity. This preserves the earlier guarded running-task Stop behavior.

The wire contract is revision 3. A daemon or dashboard of another revision reports the existing protocol-skew diagnostic. Explicit authenticated one-shot launch operations still use the same group supervisor.

## Verification

The private Unix relay discarded the entire first launch frame while leaving the actual workspace daemon and task launcher running. The independent pseudo-terminal and screen libraries observed the process output 574–590 ms after reconnect in English and German. The daemon returned the same session identifier captured in the lost frame and held exactly one session for the command. In separate English and German cases, Stop withdrew the outstanding retry while disconnected, and the task appeared exited in the overview with no corresponding daemon session. A daemon integration test also completed and explicitly forgot a task before resubmitting its receipt, then verified that the receipt could not start it again.

The standalone macOS sweep passed 41 pseudo-terminal cases, 72 daemon tests and 114 terminal laws with one existing ignore. The pseudo-terminal sweep included bilingual Stop and fleet store recovery. The independent Ajv and TypeScript delivery checks passed 13 tests with 327 assertions. The production dashboard cross-checked for `x86_64-pc-windows-gnu`. The new transport relay journey ran on macOS only.
