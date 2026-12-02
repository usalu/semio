# Net Height Integration

The existing match schema, event projection, planner, choreography and camera already pass the selected net height through. The setup hint was still displaying the men’s height unconditionally; it now shows the selected height and omits that sentence until selection.

The language-agnostic net-height scenario checks both selections through shared URLs, persisted sessions, match state and a ball crossing between the two heights. Its TypeScript test compares clearance with Three.js ray-plane intersection and the analytic vacuum trajectory. The two net-height cases pass under the site Vitest configuration. The repository test-file and typecheck fleet runs were cancelled after waiting for fleet capacity; the test was run through the repo tool registry instead.
