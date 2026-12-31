# Product settings visibility

The General Settings panel now resolves setting visibility from the shell's current product declaration. A product can hide its Driver selector or Terminology selector by ID. The same mounted panel updates when it receives a different product declaration.

The regression mounts the production settings host and renders the shared Tree. It verifies both hidden controls, two still-visible controls, and restoration when the restriction is removed. Before the fix, the host threw because it lacked the visibility predicate. All 25 tests in the canonical React ChromePanels suite passed. The two changed TypeScript sources passed the focused compiler check.
