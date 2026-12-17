# Graph Cut Progress

The pool now reports an unmeasured cut without inventing zero capacity or a blank worker size. When the broker reports both needed and offered amounts the notice labels them as such; actual measured grant and plan cuts retain their specific messages. The host retains these notice keys while the next worker runs. Scheduling and resource admission are unchanged.

The language-neutral cases use SQLite as an independent decision oracle and exercise bilingual rendering. The first run failed on the missing export; `20261216T084614771Z-80758-h3voqe` passed one test and 17 assertions. The broader grant-floor suite `20261216T084619994Z-80884-l4ijcp` passed nine and failed two expiry-booking cases: both observed 5613 MB where fixtures expected 6553 MB, with one also expecting another booking. This change does not alter booking; the failures remain unresolved and must not be reported as a full suite pass.

The same two booking failures reproduced identically against the untouched held source `source-2d2e2766` in `20261216T084645221Z-81500-x7ssn5` (nine passed, two failed; 5613 MB observed versus 6553 and 5900 expected). This establishes they do not depend on the progress edit, but does not determine whether the fixture or scheduling behavior is wrong.

Changed live files under `🏗️build/🏡️resident`: `🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs` and `🟨️.d.mts`, `🏛️service/🌐️host/🟨️.mjs`, `🧬️schema/🔣️.json`, and `🧪️tests/🧷️grant-floor/🟦️.ts` plus `✂️progress.test.ts`. No held source or scheduler was edited.
