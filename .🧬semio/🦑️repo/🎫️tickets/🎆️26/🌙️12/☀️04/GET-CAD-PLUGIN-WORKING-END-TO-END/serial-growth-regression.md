# Prepared Playground Serial Growth Fixture

The lightweight serial-growth test failed because its neutral JSON still contained obsolete `split` fields, rejected by the fixture validator. After that mismatch, its BIM positive expectation also disagreed with the current declared policy, which excludes BIM. Independent serial splitting has its own fixture and test.

Moved the fixture shape into the serial-growth schema, removed the obsolete fields, and aligned the BIM expectation with the existing policy; production eligibility was not changed. The SQLite oracle independently evaluates every fixture case against the declared policy.

Before: `repo tools exec --light bun -- test ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧪️tests/serial-growth.test.ts` failed at fixture validation (run `20261220T090509796Z-21191-cqvp1a`). After: serial-growth and independent-serial tests passed, 2 tests and 34 assertions (run `20261220T090555429Z-22755-xyw8fq`).
