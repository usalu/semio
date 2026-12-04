# Graph Ignore Checks and Git Fsmonitor

The registry consistency owner tree calls `git check-ignore` with the index enabled. A workspace Git fsmonitor daemon blocked this call and held a graph worker and its capacity lease. The command now pins `core.fsmonitor=false` for that invocation, preserving the existing index and ignore semantics without changing Git configuration.

The language-neutral ignore corpus covers ignored paths, negation, tracked files, and visible files. Its focused real-Git regression configures an isolated monitor hook, checks the hook is active, and compares owner-tree results with Git using the per-command override.

The focused regression passed with 25 assertions against real Git. An earlier run was suspended by the host warden and its short subprocess timeout expired; the successful run removed that test-only timeout and used a longer test deadline.

## Related suite verification

The full graph registry-consistency test file passed.

```text

 44 pass
 0 fail
 309 expect() calls
Ran 44 tests across 1 file. [4.22s]
```
