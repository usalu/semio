# Canonical CI test route

Run 20261227T001911574Z-62895-k2d9e9 rejected owner repo with route-targets:build-ci-definitions:0. The suite table declares build-ci-definitions and its test file exists, but the canonical repo project manifest omitted the matching script target and its test aggregate dependency. A direct scan of all build suite routes found no other missing route in that table.

Added the source script leaf test-build-ci-definitions and its sorted aggregate dependency to 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📋️project.json. The leaf uses the existing build suites script, host-resource execution policy and CI definition inputs.

Test-first: the existing live aggregate declaration regression reproduced the exact missing-route failure. After the change that regression and the language-independent JSON fixture checked by the independent SQLite route join both passed (2 tests, 5 assertions), using repo tools exec --light bun test. No release, full graph, or compiler was run.
