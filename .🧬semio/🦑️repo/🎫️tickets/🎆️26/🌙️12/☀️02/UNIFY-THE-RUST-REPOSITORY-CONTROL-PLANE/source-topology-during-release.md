# Concurrent edits during release capture

The original capture froze the list of top-level entries before the first observation. Creating a second allowed file after copying the first left it out of the resulting snapshot. In two further deterministic cases a nested directory remained after its removal, and replacing a copied file with a directory caused capture to fail. The ticket harness compared the captured tree with an independent Python walk of the live fixture.

The checkout owner now lists selected roots for each observation, treats declared dependency links as leaves of that same observation and reconciles staged paths with the new roster before reusing prior work. An unchanged file keeps its copied bytes. Content-only retries inspect the in-memory roster and perform no cleanup walk across the staged filesystem. Retry bookkeeping also accounts for the churn policy's quiet wait, which can run the observation twice under the same attempt number.

[Three original cases and Python oracle](verify-snapshot-roster-oracle.py) · [Capture harness](verify-snapshot-roster.ts) · [Matched physical rosters](🗑️generated/routes/snapshot-topology-independent.jsonl)

The maintained suite adds both replacement directions and a symlink-to-directory case that verifies the former link target stays untouched. This change followed the eaa152 release cut and requires subsequent release integration.

The complete maintained checkout suite passed 28 tests and 238 assertions. Its quiet-wait case forced one quiet sleep, zero announced retries and returned attempt number one while proving the staged deleted file was gone. [Maintained test evidence](checkout-snapshot-roster-audit.md)

A controlled capture started with 512 files and gained one allowed root file during copying. Across two complete observations it performed exactly 513 file copies. Every original file was copied once. The capture finished in 83 ms on this host. [Reproducible copy-count probe](measure-snapshot-retry-work.ts)
