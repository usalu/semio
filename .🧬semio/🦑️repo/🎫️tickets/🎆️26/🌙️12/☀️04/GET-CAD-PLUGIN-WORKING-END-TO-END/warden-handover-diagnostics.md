# Warden handover diagnostics

The successor launcher previously converted every handshake failure to `undefined`, so the running loop retried without identifying the candidate or failure. It now reports a schema-defined coarse reason and candidate PID to the loop; the loop writes the exact 16-hex candidate digest and PID once per repeated digest/reason. No error text, arguments, or environment are logged. Aborted handovers do not report failure. The handshake, readiness checks, cancellation and ownership decisions are unchanged.

The direct repository ticket runner `check-warden-handover.ts` passed four Bun tests for deduplication (independent SQLite oracle), real disposable-child exit/invalid-reply/timeout, authenticated readiness and cancellation, and repeated loop failures. The existing handover recovery test also passed. No live Warden was started, stopped or signalled.
