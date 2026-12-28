# Release acceptance audit (corrected)

The runner registers every journeys/*.ts module via its glob (lowpoly-journeys.ts:573); gallery-concrete-forest, paint-tool-scope and window-utility-scope are present. The earlier report incorrectly said forest and scope journeys were absent. Presence of assertions is not evidence that these journeys passed.

- gallery-concrete-forest selects House then the named forest, waits for exactly one instance with more than 100 position values, and waits for rendering (journeys/concrete-forest.ts:6–21). It does not assert a fixture-specific geometry signature, so another sufficiently complex single-object scene can satisfy its witness; nor does it test editing or persistence after opening. The initial House wait (>1 instances) could already be true before its selection completes.
- paint-tool-scope selects fill in the model and exercises it in UV; selects eraser in UV, checks it through Edit/Paint mode transitions, and exercises a local 3D erase (journeys/scene.ts:477–505). It covers functional cross-window propagation for these tools. It does not cover toolbar activation or other tools, nor prove selected tool independence from changing a window utility.
- window-utility-scope activates UV lasso through its UI, checks 3D move remains active, switches 3D to rotate, and checks UV lasso remains pressed (:508–519). It verifies mutual state isolation for this pair; it does not exercise the lasso or rotate gesture, verify persistence across mode/window recreation, or cover other utilities.
- Component journeys transform-face, transform-edge, transform-vertex, rotate-face, rotate-edge, scale-face and scale-edge (journeys/modeling.ts:424–512, 742–748) check typed single-component deformation, unchanged object transform, cancellation, preview and history. They do not prove free-pointer amounts, multi-component or transformed-object cases; edge and vertex selection checks count an ID without verifying its identity against the chosen geometry. Vertex rotation/scale around its own pivot can be a no-op, so meaningful multi-vertex pivots deserve coverage.

Candidate serial smoke arguments to the existing repository-owned runner, with fresh run IDs:
1. --only=boot,gallery-concrete-forest --lang=en --run-id=accept-forest-en
2. --only=transform-face,transform-edge,transform-vertex,rotate-face,rotate-edge,scale-face,scale-edge --lang=en --run-id=accept-components-en
3. --only=paint-tool-scope,window-utility-scope --lang=en --run-id=accept-scopes-en
4. Repeat with --lang=de and distinct de run IDs.

No browser or build was run in this audit.
