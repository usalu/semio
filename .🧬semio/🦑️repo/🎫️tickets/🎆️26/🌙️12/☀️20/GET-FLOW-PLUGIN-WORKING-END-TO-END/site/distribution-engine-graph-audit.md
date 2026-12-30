# Distribution engine graph selection

The site graph imported `distributionGraphEngineSelectionV1` but the distribution engine owner did not export it. The caller also supplied selected engines to a producer selector that ignored them. The owner now derives the graph selection and command environment from the same existing site-first, contribution-fallback declaration, and the producer selector filters optional engine owners while retaining Graph under the normal release policy. Undeclared selections continue to include all engines for the chosen facet.

The language-neutral `graph-selection.json` fixture is checked against SQLite's JSON selection as an independent oracle. The missing export was reproduced by run 20261227T113554101Z-73380-ri3uo3. Focused distribution tests passed 8 tests and 144 assertions in run 20261227T113653331Z-76138-zog21z; the actual previously failing site publication test passed in run 20261227T113716751Z-77170-lrrasj. No site or native build was started.
