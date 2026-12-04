# Fleet Cooldown Projection

The scheduler defines a cooldown streak as consecutive refusals for a cause. A completed action resets that count to zero while retaining any active cooldown and its deadline. The fleet projection reports that live count. The FleetLoad JSON Schema incorrectly required a positive streak, so the production validator rejected an otherwise valid fleet load at /machines/0/claim/cooldowns/0/streak.

The schema now permits zero and documents its meaning; negative streaks remain invalid. No scheduler, placement, timer, revalidation, or admission behavior changed. The language-neutral JSON cases specify the active post-success row and an invalid negative streak. The scheduler regression produces a real fleet projection, validates it with the production validator and Ajv, confirms matching work remains blocked until expiry, and confirms the next refusal starts a new streak of one.

Before the schema change, the new test reproduced the production validator error (must be at least 1). Afterward the complete cooldown test file passed: 12 tests, 74 assertions, using repo tools exec --light bun. No service or live worker was restarted.
