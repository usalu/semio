# Descriptor Fetch Warden Recovery

The archived descriptor prerequisite failure was the normal cargo fetch --locked path through fleet registry acquisition. The archived failure identifies caller 3454; the warden cancel record independently identifies PID 30553, command cargo fetch --locked, reason danger, and ancestors 3454, 98126 and 98123. The warden record supplies the attribution; diagnostic text does not.

The registry readiness operation releases its exclusive fetch lease and compiler writer custody when fetch fails. It publishes ready and fetched receipts only after successful fetch and source-integrity checks. A fresh entry rechecks configuration, storage, registry sources and receipts before consumption. The new bounded recovery wraps this complete operation, and only translates the identical captured fetch failure when its actual spawned PID, terminal signal, and time match a validated cancellation record. Source drift, ordinary SIGTERM, cancellation and nonretryable warden reasons retain their original semantics. Terminal warden refusal retains the original error as cause and in the diagnostic.

The owned capture function now offers optional spawn and outcome observers; callers that omit them retain the original behavior and diagnostics. The focused test includes a real short-lived owned child and verifies its PID, exit status, and stderr, while fixture cases and an independent SQLite oracle exercise custody re-entry and refusal cases. The focused fetch-order test passed four tests and 64 assertions through the light registered Bun runner. No Hub or dev process was launched or interrupted.

Offline fetch now keeps the actual child failure through the retry boundary. Its offline explanation is added only after the terminal failure, retaining a typed warden refusal and its original cause; unrelated source drift and cancellation are not wrapped.

Independent full fetch-order suite at 21:57 CET: eight tests and 93 assertions passed. The new Sourcing launch independently passed the real dependency fetch and entered descriptor Cargo. No live retry from this repair has been observed.
