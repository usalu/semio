# Checkout verdict and diagnostic log custody

The real local checkout worker and scheduler reproduced a dropped verdict. The worker wrote a positive, structured test result, then the cache refused its stderr object with HTTP 413. The requester got an infrastructure refusal and lost the test verdict.

The checkout worker now publishes required outputs before attempting the diagnostic-only stderr object. HTTP 413 and 507 on that object leave the verdict available. Execution metadata records the precise refusal, and the requester adds a localized notice after any already streamed output. A failed verdict upload, a denied log write, and a digest shared with a required output remain mandatory failures. Ordinary remote actions still require all declared outputs. This change has not reached the live fleet.

The neutral wire fixture now covers both optional stderr refusals, streamed stderr, an authorization refusal, and a required stdout refusal. The real scheduler reproduced the old failure before the code edit. The latest two verification processes were ended by host warden alarms `51089.473b15fd@1796389876590` and `61455.1bb5707e@1796389960739` before an assertion verdict. The normal capacity scheduler now owns the next verification, 384 MiB and one core, session 93368, with output in `🗑️generated/cad-checkout-log-verdict-after-capacity.log`. Targeted whitespace checks passed.

Dev CAD's resident graph reached 605 owner checks before a resource-transient SIGKILL and automatic restart. The exact Dev launcher remains live and port 6020 remains closed. Hub is live under a warden suspension, and native Engagement continued compiling its actual Cargo dependencies. A fresh signed cache collection preview for Linux is live in session 9284. No Linux browser submission was made.

The signed preview ID is `c7bb12566421`. The client observation timed out with the server's signed result still running in the content-store phase. That request remains the authoritative preview to poll.
