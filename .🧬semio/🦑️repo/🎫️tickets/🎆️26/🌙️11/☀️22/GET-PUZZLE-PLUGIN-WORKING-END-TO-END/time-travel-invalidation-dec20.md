# Browser acceptance after an unexpected navigation

The time-travel runner already marks unexpected main-frame navigation as invalidating the run and skips the next scenario step. The acceptance decision read only verdict counts and cancellation. An invalidated run with passing evidence from earlier steps could therefore publish a pass, including for any of the localized Puzzle journeys.

The runner now returns the invalidation reason to the CLI. The acceptance decision fails an invalidated run, and the acceptance record identifies the invalidation in its measurements and localized summaries. The report still includes the completed verdicts for diagnosis.

The repository's test configuration runs seven neutral cases against the acceptance decision and an independent Ajv schema. Under the previous pass rule, the invalidated case returned `pass` while the oracle required `fail`. All seven cases pass with the new rule. Strict TypeScript passed for the outcome and its test. A check that followed the CLI imports flagged existing transitive repository errors and reported no diagnostic in the edited time-travel files. Logs are `🗑️generated/dec20-time-travel-invalidation-red.log`, `🗑️generated/dec20-time-travel-outcome-green.log`, `🗑️generated/dec20-time-travel-invalidation-typecheck.log` and `🗑️generated/dec20-time-travel-outcome-typecheck.log`.

The current Puzzle Wasm receipt and managed browser support outputs are still absent. These regressions check the acceptance gate and do not execute the installed guest or the six localized browser journeys.
