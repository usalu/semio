
# Concurrent frozen source receipts

A deterministic real child process published its consumed path while another producer was collecting its inputs. The previous read-modify-write lost the child’s path. Each producer now publishes an immutable receipt with the existing schema, using an atomic same-directory rename. The snapshot judge reads the byte-sorted union. A malformed record or incomplete write causes the judge to compare the entire source closure. A neutral overlapping-producer fixture uses SQLite as its independent set-union oracle.

The full frozen suite also exposed a collision between the capture manifest and the execution-input manifest. The execution publisher had overwritten its lane’s capture manifest, so the subsequent lockfile adoption code saw an empty file set. They now occupy distinct files, and lane retirement handles both. Real child tests exercise adoption of a changed lockfile, preservation of a concurrent peer edit, and whole-closure judgment when a command provides no receipt.

The admitted final run passed all 50 snapshot, frozen-judgment and execution-manifest tests with 249 assertions in 2.50 seconds. An earlier unreserved run timed out during the existing 4,010-row ledger stress test under host contention.
