# Bounded compiler partition receipt reads

The normal partition budget and repositoryStrictStorageV1 use image.json to pin already published geometry. The reader previously loaded the entire file and followed a final symlink. Exact Bun fixtures showed it accepted a 4,097-byte receipt, a 128 KiB receipt and a symlink target (20261217T085628966Z-94437-4nmz60).

The reader uses the native directory contract's 4,096-byte receipt limit, compares the named file and the opened descriptor before and after the read, and requires one regular file link. Its buffer is at most 4,097 bytes, including a trailing-byte check. A missing receipt is distinct from an invalid or changed one. Valid already published geometry still pins the budget.

- The eight receipt cases passed in 20261217T085719092Z-95903-eltbqc. SQLite reproduced all eight outcomes in 20261217T085628965Z-94438-qy87hp.
- The budget pin rules and independent Nx capacity/namespace check passed four focused tests in 20261217T090034982Z-486-3puf60. The Nx fixture now follows the closed fixed-geometry declaration and continues independently checking partition overlap and funded child room.
- Running the whole budget file directly under Bun still failed its separate owned-execution fixture because the original captured runtime provider was absent. The public dry run routed it to the storage-budget suite with no launcher. That fixture requires a separate route correction.

This protects sizing reads and does not issue, attach or publish a compiler partition. The tests used real fixture files on macOS, with Windows and Linux execution pending.
