# Replica Read-Only Audit, December 12

At approximately 03:52 UTC, `repo replica status --json` reported the store reachable and daemon PID 34899 running. The local shared-source trust record had lostKind and verifiedMs both null. This does not establish verified convergence. The coordinator retirement by g1-server remains active for stale-base writes until the publish-level-2 guard; no rejoin or retirement change was attempted. The queue reported 342,673 incoming events and unknown outgoing work; lost count was 2,917. The g1-server origin was 3,176 events and 1,319,738,004 bytes behind according to the local status. The local convergence record had no items but predates the fresh backlog observation.

The coordinator attestation recorded publishCode 2, sync true, incoming queue 2, and a live event source; its convergence record at 1797047405581 reported converged with no items. Its attestation also recorded 246 health failures and a pending generation not yet adopted. These are point-in-time reports, not proof this machine has consumed its state.

The current store snapshot identified by status was g1-m06, HLC 1797046781608-000000-g1-server, approximately 285 MB. Its manifest contains encoded paths and mixed put, link and delete operations. A preliminary narrow text scan did not identify comparable recent PDF source puts; it is not an authoritative comparison and cannot establish whether PDF sources or local edits differ. The backlog and retirement mean the current local source cut must not be assumed equal to the coordinator snapshot. No replica state, peer state, or source was changed in this audit.

## Three Source Entries

The snapshot manifest at `/Volumes/semio-store/v1/snapshots/g1-m06/1797046781608-000000-g1-server.json` was scanned as JSON manifest entries. The exact source paths and snapshot put events are:

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🪟️windows/🦀️.rs`: HLC `1796918231633-000155-g1-server`; snapshot and local SHA-256 both `767a8fe5a2c841516f0340b6c00a5cee026adc28ff39fd259ae06bdf62da2029`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs`: HLC `1797026412343-000000-g1-server`; snapshot SHA-256 `083857beb2b176383ef947bba24b19ebdbe0da907a784f5d58576f9e3a11674a`, local `a83154a4dbf35403695a146ccb054bfb734a69fc459dc1d725e072fd6403c4a0`.
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🟦️.ts`: HLC `1796965379340-000152-g1-server`; snapshot SHA-256 `567b7b72c10e26059a9a32b9212f084a9ac0eb6622c123b471c08a048b1f39e3`, local `1709391c23c510037f30b404f4f4855f6754c567e97b5cb800779a9fca05f9b5`.

The local three hashes match the prior held-cut check in run `20261211T033109285Z-26741-7l768s`. The snapshot also has separate matching-suffix link entries under the cache index; these are distinct paths and were excluded above. The content-addressed store blobs of the two differing puts were compared read-only. The Stdio blob differs by exactly the previous-output equality read: snapshot uses the observed `read`, local uses `readFileSync(physical(...))`. The reserved routes differ substantially: snapshot dispatches interaction actions inline, local routes them through the reserved shared-host commit and contains independent fault-page changes. Behavioral compatibility and complete integration are not established.

A follow-up read of the last five JSONL segments per peer, 70 files total, found no newer matching events after the snapshot HLC. It is a bounded tail scan rather than a complete fold of all journals and does not prove the latest authoritative value. The local stored conflicts record contained 315 rows, latest atMs `1796888017716`; its only PDF-path row is an older PDF Cargo.lock conflict atMs `1796161597592`, with no row for either differing source path. No conflicts were acknowledged and no live source was overwritten.

## Coordinator Journal Boundary

The snapshot cursor for g1-server is segment 1461, byte 1,240,625. At the follow-up read its head was segment 1461, byte 1,268,110, HLC `1797047903349-000000-g1-server`. Parsing all 27,485 available bytes from that cursor to the observed head found no events for any of the three exact paths. Thus the snapshot values remain the latest g1-server journal values through that observed head; this does not fold the other peer journals or prove the coordinator current folded values.

At wallMs `1797047884507` the local g1-m12 attestation reports daemon code `5b809c526004dc070e57034c24685b2e7561d4142696ac8acb02e93d4dc6289e`, publishCode 2, sync true, and incoming queue 366,599. Its g1-server cursor was segment 494, byte 1,179,205; the store retirement previously observed remains a separate coordinator state. A convergence record at `1797047678306` says converged, but its relationship to the large incoming backlog is not established, so it cannot establish full current peer convergence. All reads were observational.
