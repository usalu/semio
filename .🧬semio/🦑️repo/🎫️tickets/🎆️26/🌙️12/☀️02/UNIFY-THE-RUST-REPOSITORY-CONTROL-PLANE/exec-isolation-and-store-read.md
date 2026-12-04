# Exec isolation and shared-store health reads

## Concurrent real commands

Two concurrent selectors using the same project graph reproduced a command mix-up. Both requests selected the same project with different programs. Planning the first request picked the second program, and a declared target with the same name was overwritten. The failure was reproduced in a shared in-process graph. There is no evidence here of a command mix-up between two separate OS processes.

The command now travels with its own selection. The planner builds a private view containing only those project roots and command targets. Both the neutral and Bazel planners use it. The Rust task worker consumes that view through the original invocation's admitted graph channel. The original graph keeps its declared targets, and the Semio recursion check includes the literal command identity.

The shared fixture exercised both concurrently selected command vectors, a previously declared target and a separate ordinary run on the same graph. Three Bun suites passed 39 tests and 5,127 assertions against selectors, admission, independent option parsing and SQLite. The TypeScript compiler accepted the change. Two real public invocations in English and German ran four uncached children across two projects using the integrated Rust binary a9f548b39029. The child receipts verified each project name, working directory, relative root and literal arguments. The public test observed the Rust task planner in both runs.

## Inaccessible shared store

A public test on macOS waited 120 seconds before starting its source capture. It reported a broken tree even though it had observed no broken record. An independent experiment on the same host found the pool read of the consent-blocked network volume remained alive after its timeout. The existing filesystem probe could detect the inaccessible volume and terminate naturally.

The physical edit-health reader now checks the existing store gate before enumerating origin records. The regression fixture first failed when intact records came back despite a denied gate. It then passed across granted, denied, missing, stalled and consent-pending states. The full edit-health suite passed 29 tests and 180 assertions. Reading the actual inaccessible volume returned an empty record set after 5.013 seconds and the process exited with status zero. This duration is the configured first-probe deadline. These measurements cover the consent-blocked shared store on macOS.

The public Bazel argument suite passed 3 tests and 54 assertions through the ordinary source-bound `repo test-file` entry. The run included Nx and Bazel literal child execution, graph schema validation, and rejection of malformed execution declarations. Two test assumptions needed correction: a transpiled test helper had lost its template renderer binding and the schema-negative test expected a command to modify the original graph. The public process exited zero without the previous 120-second edit-health delay. The verified source snapshot was `4ea06d42e79f`. One of its 749 inputs, the process reaper schema, changed during verification, so this particular result applies to that snapshot.
