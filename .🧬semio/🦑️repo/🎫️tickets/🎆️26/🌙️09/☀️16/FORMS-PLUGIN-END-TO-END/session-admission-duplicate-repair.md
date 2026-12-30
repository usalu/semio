# Session admission duplicate repair

The cab31e9b4963 guest failed E0592 because the retained command full operation declared session_admission_wait twice. The canonical root method returns Result<Option<...>, ValueError>, guards worker/cancellation/terminal states and propagates admission errors; the sole jobs caller uses ?. The producer duplicate returned Option and suppressed errors. Removed only that obsolete duplicate, retaining the Result contract (independent comparison 20261227T133653305Z-18138-9dhz4z).

A static definition count failed before (20261227T133720746Z-19347-d7e2wn) and passed with the Result signature and fallible caller after (20261227T133736637Z-20021-wrd6l4). No Cargo or heavy build was run.
