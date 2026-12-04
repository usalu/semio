# R3 result (12/03)
- H467b: refused by live flux only (missing export createTestFileCargoCountStreamV1 in runner, now present live; typecheck had passed). Stage unchanged vs live bases -> /Users/ueli/semio-wave-sp/1201/R3/H467c (merge-only).
- H479: restage was a clean 3-way merge (component-pass) -> /Users/ueli/semio-wave-sp/1201/R3/H479b. The typecheck errors are in the untouched jobs test (optimizeComponentCoresV1 signature, live red); the build-suites test is load-timeout (5 s, load 55; stage adds no test file). Not stage-caused.
- Queued H467c, H479b (after H467c) in H403 queue.txt.
