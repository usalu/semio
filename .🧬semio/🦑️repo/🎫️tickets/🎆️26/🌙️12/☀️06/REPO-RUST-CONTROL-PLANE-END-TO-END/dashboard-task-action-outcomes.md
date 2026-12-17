# Dashboard task action acknowledgements

The workspace daemon sends a typed result for each incarnation-bound restart, force stop, and fallback stop. The terminal previously discarded these messages. A start failure could still produce a failed session update, but a stale incarnation or refused action could leave the operator with no feedback.

The terminal now remembers each successfully queued action's request ID, session ID and operation until its matching result arrives or the link closes. A refused result enters the existing localized diagnostics under its original operation. A matching acceptance retires the correlation. SessionChanged remains the source of task display state, so an accepted reply's embedded snapshot cannot overwrite a newer projection. The existing capacity bound gives the operator a localized notice before too many actions await replies. Failed sends do not reserve correlation entries.

The neutral fixture covers a matching refusal, a duplicate, a foreign request ID, a mismatched session, an acceptance and a result after disconnect. SQLite matched the six expectations. The [isolated Rust probe](dashboard-task-action-outcome-proof.py) compiled the actual terminal request and result branches under a 384 MiB Repo grant. Run `20261217T055348982Z-29604-uupdjb` passed two tests, including send failure and the outstanding request limit. The mounted terminal test adds English and German diagnostic checks with the ordinary headless view harness.

The isolated host proof uses transport doubles. The full terminal crate and physical Linux, Windows and devcontainer execution remain unverified. No dashboard process ran.
