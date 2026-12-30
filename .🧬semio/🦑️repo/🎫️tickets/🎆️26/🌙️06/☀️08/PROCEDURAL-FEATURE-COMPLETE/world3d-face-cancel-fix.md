# World3d selected-face cancellation

The real selected-face R3F callback forwards its originating pointer ID into the retained face-drag session. The World3d release owner clears the matching session on cancellation before other early returns and never commits it. Releases from another pointer cannot retire or commit that session; the matching normal pointer-up still sends the existing worldFaceDragEnd action with its computed distance.

The neutral fixture drives the actual active-utility and release hooks, the framework GestureRecognizer, React Testing Library, jsdom and a Three.js orthographic camera. It explicitly establishes no marquee. Its selected-face session stands in for the R3F raycast callback; it does not mount a WebGL renderer. Six cases cover moving and stationary cancellation and release, unrelated pointer cancellation/release, and eventual completion by the owner. Before the fix, the moved cancellation and both unrelated-pointer cases committed erroneously (receipt 20261228T120953580Z-7312-u9dfqa).

The existing engagement-pointer fixture lacked the already-required gestureOwner. Its stable hostRef is now passed as gestureOwner, matching the same ref used by its input-ledger assertion. The real host uses the shell root ref or its local root ref.

Focused verification: 48 tests in the face-cancel, engagement-pointer and marquee-abort suites passed, receipt 20261228T121252919Z-14735-hewb5h. The ticket-local world-face-vitest.ts runner sets jsdom and resolves the local React singleton. The earlier uncorrected fixture run failed 26 tests on an undefined WeakMap key, receipt 20261228T121109463Z-10503-5noa0b. TypeScript transpilation syntax checks passed for all seven modified TS/TSX files, receipt 20261228T121319719Z-15611-reer4d.

No native build, full TypeScript typecheck, mounted WebGL/browser test, or lost-pointer-capture behavior was claimed. The neutral fixture does not establish end-to-end rendering or selected-face raycast delivery.
