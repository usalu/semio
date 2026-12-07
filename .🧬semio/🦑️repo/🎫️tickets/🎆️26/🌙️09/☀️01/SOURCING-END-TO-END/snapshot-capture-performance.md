# Snapshot Capture Performance

A synthetic capture of 3,000 small files in 12 directories, with settling and read-only chmod disabled, measured 322.3, 369.4, and 362.5 ms before the change and 281.8 and 284.3 ms after it. Means: 351.4 ms and 283.1 ms, a 19.4% reduction on this machine; these short measurements are sensitive to background load and do not estimate the full checkout. Both produced digest `e10a9bf5d9ee5ae9d004f00857536221103a4f44bf350ed59aaf576d649d5268`. The reproducible input is `snapshot-capture-bench.ts`.

The capture now shares directory creation promises per parent and clears them after a retry, avoiding repeated mkdir calls. It removes only previously staged leaves and copies with exclusive creation. This also fixes the pre-existing regression in which an unexpected private-stage leaf was silently overwritten. Retry topology tests, the planted-leaf regression, the existing independent fixture, and a new wide-tree JSON fixture independently checked with Python all pass (9 tests).

## Directory creation before sealing

The capture now creates only the deepest observed directories in each branch. Recursive creation also covers the ancestors. The existing bounded filesystem pool handles those independent requests and drains outstanding work before cancellation or failure removes the stage. Files and directories already copied remain subject to the same snapshot custody checks.

The benchmark adds 1,200 empty three-level branches to a 3,000-file tree. Five runs before and five after produced the same file digest. Median capture wall time was 1092.3 ms before and 510.6 ms after. The samples ran sequentially under changing concurrent native load. This is a synthetic measurement and does not isolate a live-repository improvement.

The wide fixture includes empty branches both beside and beneath existing file parents. Python independently checks the physical roster and receipt digest. The 13 focused tests passed with 103 assertions, including topology changes, cancellation and reuse. The entire capture and lock-settlement pair then passed 39 tests with 279 assertions, including a real two-build Cargo fixture that compares its consumed snapshot sources with an independent build. Three existing warm-reuse tests had been exercising the default Cargo-lock settlement path, which disables early reuse by design. Their no-Cargo fixtures now explicitly disable settlement to exercise the intended path. Default snapshot settlement behavior is preserved.
