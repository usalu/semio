# Distribution regression, December 29

Run 20261229T115846529Z-5226-sm9m80 exposed missing finite BuildScript received-cut method and missing DWG Pages registry entry. Restored both from captured 4968f7d7db9a, grafting the method onto the current distribution and using its current siteShellEnvironmentV1. The local-site managed products partition remained correct via the products variable; adjusted its AST assertion to verify the binding and use.

Focused finite Vite, Pages schema and distribution runtime-link tests passed: 14 tests, 36 assertions, run 20261229T120057667Z-10438-vjqt5p. The restored runtime has not been exercised by a complete production build.
