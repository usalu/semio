# Launcher ready request blocker

Launcher build `20261216T160733825Z-91445-1v8luu` failed E0308 in terminal sessions because the deferred open effect now requires a `ReadyRequest` but its producer still supplied a URL string. The terminal dispatcher also already passed a request and injected opener to the former single-URL method. The sessions owner now captures session ID, PID, start time and verified URL together, then rechecks that exact incarnation and URL before invoking the opener. The existing shared-vector tests now assert the request fields, and a focused witness rejects a replaced task without launching.

The changed source and test parsed successfully in `20261216T163856323Z-50107-i2ctne` and `20261216T163856335Z-50106-uu08iu`. These checks do not type-check or execute the code; a fresh launcher build is required. No dashboard runtime was opened.
