# Persistent State Recovery

The held owner uses `persistent/development` below the state partition, an immutable policy-bound pending intent and a separately charged persistent-state allocation. The retained and live policy constants are identical. Its recovery decision permits a matching reserved charge and intent with absent child to resume, then the native child owner creates or opens its backing, verifies `image.json` and backing identity, writes the binding and commits the charge. A present child without a receipt is refused rather than adopted. Backend selection follows the explicit native storage selection.

After the missing normal `persistent` directory was created by the parent agent with physical-path validation, the observed namespace was empty; the parent contained the pending record and storage journal. The state owner must validate the actual allocation, intent, policy and backing under its leases before it can establish the child. No pending record, backing or child was altered by this investigation.

## Live owner repair

The state owner now creates the exact policy-derived namespace nonrecursively after charge and intent admission, under its existing metadata gate, with parent custody rechecks and same-device, directory, non-symlink and parent-identity checks before opening the child. Existing child backing and recovery records remain under their original owner.

Focused `repo test` passed 1 test and 13 assertions, including the independent SQLite oracle for fresh, existing, symlink and foreign-device cases. Run `20261217T094106046Z-12043-0d08hj` used source snapshot `cad233a2a304`; the observed test inputs were unchanged when it completed.
