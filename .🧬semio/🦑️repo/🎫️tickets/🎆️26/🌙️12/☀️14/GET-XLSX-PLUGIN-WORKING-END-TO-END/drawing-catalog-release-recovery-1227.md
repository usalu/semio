# Drawing catalog recovery for XLSX release planning

The running project graph repeatedly reported a changed drawing companion-5 manifest. In the live workspace that manifest and the sibling companion-3, companion-4 and companion-6 test manifests were absent. The native package registry still listed all four, and its archive test row used an outdated package name. The actual Drawing workspace lists 51 members. Before the fix its catalog law failed with 51 actual owners versus 55 expected in run 20261227T083600271Z-6622-t0ir6q.

The authored native package registry and its fixture now agree with all 51 live Cargo workspace members, including the ordinary editor test owner. The existing law validates the production reader, the neutral census and mutation cases, independent Ajv schema decisions and an independent SQLite comparison. It passed in run 20261227T083648537Z-9267-6ym025. A separate Python tomllib comparison read every actual Cargo manifest and verified the same owner count and identities.

The drawing workspace's standalone Cargo.lock still has stale owner rows and wider dependency changes. An offline locked metadata check is queued through repo Cargo; the lock has not been rewritten. The Pages release and component description are live. No new Pages output is available yet. See [graph inventory audit](./graph-inventory-companion-audit.md).

## Standalone lock at 09:18 UTC

The managed offline reconciliation reached Cargo after host admission and ended with exit 101 because the local registry cache lacked the dependency `blake3` required by the Drawing editor interaction crate. It did not establish a reconciled lockfile. The same managed metadata operation was submitted with network resolution allowed in run 20261227T091815047Z-35104-tynr2m. It was still waiting for a 512 MB tool-query grant at the latest poll. The main release and provenance jobs are separate and still live.
