# Full DAG layout verification

`check-dag-full.cjs` passed against 508 packages. The input combines the existing diamond and cycle fixture, a consumer with a transitive prerequisite, and 500 isolated packages. Graphlib supplies the reference strongly connected components and the set of connections between them.

The check also covers prerequisite-to-consumer placement, distinct card positions, a separate block for isolates, the selected representative of the cycle, critical edges, layout proportions, and an empty filter.

## Web overview and controls

The rebuilt local web dashboard opened with 5,643 nodes and 12,435 links between components, representing 5,840 packages. Each strongly connected component has a single node. Its internal links and duplicate connections between components are excluded from the overview count. The neighborhood still has a progressive expansion limit. Full graph includes all matches.

The live Chrome run of verify-dag.cjs passed with every component in the fitted overview. It exercised rectangle replacement, additive, subtractive and toggle operations, inversion, selection paging, framing, middle-button and Space panning, keyboard selection and clearing, neighborhood navigation, comparison, filters and German phone-width layout. The existing in-app browser showed the same counts after reload. Pinch gestures were implemented but unverified on physical hardware. This change covers the web graph. The native clients were unchanged.

The repository launcher did not produce the binary and the feature runner did not report a result. The native offline build succeeded. The local worker was refreshed with the new executable and remains active for review.
