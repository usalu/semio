# Batch generated-output contract lookups

Current graph owner discovery resolves relative Source imports by checking the exact path, its ancestors, and eligible extension alternatives. Each of those queries previously scanned the entire generator-contract catalogue. The owner-admission tracker recorded the ordered matching contract keys and then the fields of the matches. An empty answer is a recorded fact too.

The resolver now scans the catalogue once for the candidate paths of one synchronous import resolution. It consults and records answers in the original order, and probes the same physical files only when an inferred extension requires that check. The temporary table holds just the candidate paths and matching contract keys. Every new import resolution reads its supplied contracts, including mutable test inputs. Registry ownership, authored task existence, producer ambiguity, and physical alternatives continue through their existing checks. Taxonomy Source loading and whole-graph observation round lifetimes retain their existing custody rules.

## Measured resolver workload

The control reads the actual production resolver and contract tracker from accepted Source cut `a0b748869965`. The updated variant calls the live authored production functions over the same physical Source. The corpus contains 533 relative import requests extracted from the authored inference tree and 50 exact ignored-output queries whose producer declarations physically exist. The taxonomy has 39 contracts, 79 declared output roots, and 50 eligible ignored-output paths.

| Per 583 requests | Control median | Batch median | Reduction |
| --- | ---: | ---: | ---: |
| Wall time | 10.304 ms | 6.592 ms | 36.0% |
| Process CPU | 12.282 ms | 7.728 ms | 37.1% |

Fourteen pairs alternate invocation order in one pinned Bun process. Each timed sample executes eight corpus passes. An independent Python matcher checked all 583 output values. Both variants emitted exactly 6,348 ordered tracker facts, SHA-256 `97055b5cf9098ec372534f79d94d3f8f65649a48854041851fbdd08f2a7dc21e`. These timings cover generated-output resolution with tracking. Whole-command startup, graph scheduling, and graph publication are outside the timed interval.

The maintained neutral SQLite fixture reproduced an unnecessary second scan in the previous resolver, reading 100 unrelated output paths where one pass requires 50. The updated route passed 12 tests and 211 expectations across owner observation, selection, and live contract rows. The focused strict TypeScript declaration check also exited successfully. The regression checks same-object mutations after both a positive answer and a recorded miss, duplicate and overlapping paths, and an extension fallback whose competing physical file appears and disappears between calls.

## Public fresh graph smoke

The ordinary selected Semio Inputs command progressed through authenticated implementation Source capture and reached `graph.host.plan`. The real graph slice requested 6,553 MiB, with a 2,622 MiB minimum under the 2,048 MiB host floor. The request timed out after about 104 seconds in that phase without admission. Cancellation released the leases and fixture cleanup retired its graph service. No full public latency claim comes from this run. The physical fixture now stages the three Nx arguments schemas that the authored module reads through computed URLs. The scoped public companion ran the actual selected-owner resolver under an issued Original through its established direct fixture door. It passed all 10 assertions, checked physical source and dependency output, and had 1.618 s elapsed through the frontend. The door runs the production owner-discovery function without a resident graph schedule. Its pass qualifies that slice independently of the unadmitted full graph run.

## Reproduction

Run `prepare-generated-contracts.py <accepted-source> <output-json>` through Repo's Python tool portal. Run `measure-generated-contracts.mjs <accepted-source> <output-json> <accepted-source> <current-workspace>` through Repo's pinned Bun portal. The exact physical Source files changed are listed in [generated-output-contract-materials.txt](generated-output-contract-materials.txt). Machine output is in the ticket generated directory under `generated-contract-paired.json` and `generated-contract-maintained-all.log`.
