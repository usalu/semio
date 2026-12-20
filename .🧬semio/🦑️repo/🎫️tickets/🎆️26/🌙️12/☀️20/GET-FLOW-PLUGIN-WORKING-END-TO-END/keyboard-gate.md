# Keyboard Test Import Gate

The project-graph failure was reproducible from the live tree: the root UI keyboard test imported `./🟦️.tsx`, which did not exist. The Radio and RadioGroup implementations are owned by `🧱️elements/🔘️Radio/🟦️.tsx`. The test now imports that owner directly and uses the same CSS.escape test-environment setup as the colocated Radio keyboard test.

A static check resolved the new import, confirmed both named function exports, and confirmed the JSON fixture exists. A scan of relative imports in the UI subtree found no other unresolved actual imports; remaining apparent matches were Vite `?raw` imports or string literals in a package-contract test. The initial Vitest run waited for capacity and was cancelled. A focused `repo tools exec --light vitest` run with jsdom and one worker passed both matching keyboard test files: 16 tests passed.
