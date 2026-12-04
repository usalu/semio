# Indexed Unit Inventory Performance

The indexed unit command uses the registered Git reader to select tracked and untracked paths by the authored language patterns. Rust and TypeScript check physical existence only for the selected tracked rows. This preserves missing and sparse tracked-file semantics without asking Git to classify every tracked path for deletion. Git still applies its index, nested-worktree boundaries and standard ignore rules to the untracked rows. No Git index, configuration, or alternate inventory cache is written.

## Measured Cost

| Read-only query on the shared checkout | Elapsed | WIT rows |
| --- | ---: | ---: |
| Tracked selection | 0.307 s | 43 |
| Git deleted selection | 10.564 s | 0 |
| Git untracked selection | 11.603 s | 0 |
| Git untracked selection with directory collapsing | 11.219 s | 0 |
| Previous combined Git query | 21.620 s | 43 |

The public `repo units run --for=wit --only=wit:semio:jcoprobe@0.1.0 --json` took 22.330 s cold and 21.886 s and 22.277 s warm before the change. The new implementation took 12.753 s cold and 14.138 s and 12.078 s warm. Median elapsed time fell 42.8% across these first and repeat runs. The registered Git untracked walk remains the main cost. The tracked package's receipt key and result continued to match the retained engine.

## Verification

The full native checkout plan emitted 43 source paths in 27 unit rows. That is exactly the set from the original combined Git query. Its native profile recorded 12,428 ms for source inventory and 86 ms for planning. Measurements and the full plan used immutable macOS candidate SHA-256 `3d5f1be3e6bf3619d8ad97e797fbd5b6be45d9531eb38784402683246b4cb720`.

The publication candidate SHA-256 `900b9db99ab1a02a89b70b3734f6b0f4d593c635ad2f4c7df63677c700fe995e` includes the final portable path guard. Four public tests and 79 assertions passed. The neutral mutation fixture compared Rust and the TypeScript projection against the registered Git provider's original combined output. It covered a tracked ignored file, ignored untracked files, ignore negation, a nested Git repository, a tracked path whose ancestor became a regular file, and a tracked deletion accompanied by an untracked replacement. Existing WIT emission, receipt reuse and cancellation cases also passed.

The targeted Rust stream-decoder test passed. A stale scheduler queue test import had prevented the CLI test target from compiling. The import now resolves the scheduler snapshot through its parent module.
