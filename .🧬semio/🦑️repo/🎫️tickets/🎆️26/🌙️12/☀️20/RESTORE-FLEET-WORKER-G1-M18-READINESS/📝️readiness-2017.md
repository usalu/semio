# Readiness at 20:17 UTC

The fleet worker record briefly showed dependencies stage 3/6 running on attempt 418, with no refusal or fault in that row. A subsequent why-not-ready call reported a memory-guard hold and the retained unrestorable promotion error. The replica daemon PID 36025 remained live, and its incoming queue was 11,391; the recovery guard also remained live.

The current trampoline and collector implementation hashes remained bf5057cd25dbb9d57eb02578179684ed9e13c530a1763601334ea1a694cfed3a and cde3c40db4e40ed311abc4e130076e461d551496688f93b44e275d51fc4d9e64, respectively, so the identified queued revisions had not yet arrived at the time of this check. Direct disk usage showed 26,777,493,504 bytes free, about 1.01 GB above the checked-out policy disk floor field, which the capacity report labels as a soft watermark. Memory admission was also tight, and the two small read-only inspections waited in the capacity queue.
