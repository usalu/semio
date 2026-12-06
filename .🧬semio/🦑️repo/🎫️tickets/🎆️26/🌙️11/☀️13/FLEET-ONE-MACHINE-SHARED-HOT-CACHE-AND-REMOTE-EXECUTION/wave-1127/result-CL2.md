ready to land: /Users/ueli/semio-wave-sp/1204/CL2/stage

# CL2: a test file declares cpus, isolated children run in parallel

Queued: `CL2 /Users/ueli/semio-wave-sp/1204/CL2/stage CL1` right after CL1 (precheck OK). Two tree files stack on CL1's tree files (invocation harness, isolation tests).

## Root cause of "foreign" mounts
Siblings shared one private repository root. The funded parent's verification saw a sibling's mounted child image under that root; `nativeLiveChildV1` found no lease holder (the sibling was mid-birth or mid-retire) and classified it foreign. The refusal is correct production behaviour for leaks. Fix: each isolated child gets its own private root, issued and retired by the parent through `registerIsolatedChildRootIssuerV1` (a child-owned root hangs: its own worker still holds the mount at retirement).

## Design
- Schema-first: file-budgets entry gains optional `cpus` (integer 2..8), plus vector kinds `cpus` and `children` in the Python oracle and corpus (422 vectors).
- Gate: `testFileChildrenV1(declared)` caps by live plan jobs or by the bun-test worker policy. `prepareTestFileCapacityV1` asks `preferredJobs` = cpus with per-job memory; the runner (`test-file/run`) reads the file's cpus and passes it to the existing capacity grant. Under load the grant is fewer, down to 1 (serial, no private roots).
- Harness: a pool starts at the first isolated test that really runs (so in-process scenarios never share the host with a child) and keeps up to the granted width running; run-ahead children for unselected tests are killed and swept at `afterAll`.
- Closures test declares `cpus 2`, 2300 MB (measured peak 1709 MB x 1.3).

## Proof (direct bun, nice 15, transpiler cache off, overlay with CL1 under CL2)
- file-budgets tests: 9 pass, 1 skip, 0 fail. Isolation tests: 10 pass, 1 fail (the pre-existing "never widens its authored body timeout", identical without CL2). test-file tests: new test passes; the other 8 failures are identical without CL2. Stage-restricted tsc: 0 errors in staged files (one pre-existing error in unrelated snapshot/frozen).
- Closures test, cpus 2: 25 pass, 0 fail.
- cpus 4 (and the first pool design that started children at the first test) flaked: in-process scenarios saw the sibling's headroom/mount counts, and 2-3 of the 12 children failed with `Exact created Native physical identity required` (the `hdiutil info` roster not yet listing a just-attached image under concurrent attach). So 2 is declared.

## Caveat: wall time not demonstrated
Host load average was 65 during the cpus 2 run (1340 s wall), so no fair before/after exists. Earlier numbers: CL1 serial 649 s; cpus 4 pool 553 s with 3 failures. Expect a modest gain at cpus 2; re-measure on a quiet host.

## Follow-ups
- The kernel-roster race in `exact()` / `observe` (cleanup command) is the real limiter for cpus above 2.
- Concurrent `diskutil image attach` wedged the host for about 15 minutes after stuck attaches and my kills.
