# 🚫️ Refuse results of an old output contract (planned, 27 December)

Asked for by lean-builds, which decides this for the main session. g1-m12 writes version 3, the current one is 5: 444 results with 2.14 GB between 11:00 and 12:00 that no current machine can use.

## Rule
- Refuse a unit result whose version is two or more behind the current one. One behind is stored.
- Only writes; reading and the build on the machine are untouched.
- An unknown version is stored.
- The answer names the reason and both versions in English and German; the server counts it.

## Checked by reading
- The server already reads `unit.json` on each write (`declarationOf`). `keyComponents.components.determinism` in it is a short hash of the version, to be compared with those of the known versions.
- Answer 422, as for "stale on arrival". In the client of fc3819f4fcd (23 December, version 3) it ends the job without a retry. That m12 runs this commit is an assumption.

## Limit
Files are uploaded before the result, so the upload is not saved. Without an entry the files are free to be collected.

## Tests to write
Two behind is refused, one behind stored, current stored, unknown stored, no `unit.json` stored; both languages; counter; independent model for the comparison; the client's outcome for 422.

Order: after the measurement of 5a8's requests.

## Stage `refuse-old-contract-stage` (after `cache-auth-stage`, `miss-class-stage`)

- `🖥️server/📇️contract`: the rule, its texts, test vectors and a Python model.
- The server reads `unit.json` once per write for both questions, "outdated" and "stale on arrival". An outdated result gets 422 with both versions in English and German; it counts as `rejected` and `rejected-outdated` in the status, and the log names the machine and both versions.
- The cache role hands over the current version from the schema of the unit cache. It is read when the role starts: after a new version lands, the role still knows the old one until it restarts and is then one version more lenient.

Tried in a scratch copy against a real small server on a local port: 3 tests green; the Python model agrees with the vectors. Typecheck, the existing server tests and the real run follow after the hub's reserved window.

## Real run (27 December, 16:31 to 16:52, `rce-contract-check-stage`)

`cache-auth-stage`, `miss-class-stage` and `refuse-old-contract-stage` together, 8 test files:

- 35 tests green in 8 files. The type check has no error in a file of the three stages; its 29 errors lie elsewhere, 11 of them in the dead upload gate.
- One red, not from the stages: `📊️status-contract.test.ts` "authenticated status distinguishes a constrained backing disk from a full image" calls `casOwnedVolumePartitionV1`, which the module does not have. A note of 22 December already names it.
- In force only after a restart of the cache role.
