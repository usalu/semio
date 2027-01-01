# Section cold-outline pointer guard

The mounted Section cold-outline proof installs a listener that must fail if pointer input reaches the Section surface before keyboard-only completion. The instance-addressed surface form ends with a closing bracket after the quoted window ID, but the prior guard tested a suffix without that bracket. It therefore missed pointer events for those mounted surfaces. A JSDOM event fixture reproduced the false negative in run 20261231T193649153Z-51703-ln7n5y.

The guard now passes the existing pagesWindowSurface selector into the page context and applies it to every Element in the event composed path. This matches both direct and instance-addressed forms consistently with the rest of the Pages harness. The language-neutral bim-section-pointer-guard.cases.json and SQLite oracle cover the two valid forms and nearby nonmatching surfaces. Run 20261231T193716206Z-58003-yhk1qm passed 25 tests and 99 assertions across Section and Plan navigation, World receipt and browser suite capture. The 89-file browser suite digest is c35d9c1576b38f8ce8d554ee413a21a1617031d3dfa6f5c56a2a8d1cc0b72025.

No browser job or release selection was changed. The simulated event test establishes the harness behavior, not a successful mounted candidate navigation proof.
