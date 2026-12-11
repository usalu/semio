# WGPU Browser Proof Admission and Canonical Payload Pages

## WGPU Browser Proof

The WGPU launcher verifies each proof's serialized bytes before it starts a listener. The queued retained publication uses the recorded Layout module and stamped-bundle digests. A fresh publication can supply its separately produced proof hashes. The launcher requires a descriptor, bridge and Wasm core in the Layout proof, and its loopback requests refuse redirects and proxies. Four neutral proof cases passed both the Python production reader and Bun SHA-256. A direct run with the wrong expected proof digest failed before listener startup. The five archive recovery cases also passed again. No mounted recovery has run on the new renderer.

## Canonical Payload Get

The Event Log added an owned, bounded page source that fences record mutation and log generation. The canonical SQLite-named executor now uses it in its actual PayloadGet route. Admission inspects the record length without allocating its contents. Each subsequent executor turn copies at most one 16 KiB DB page. The read slot retains the real record source, operation ID and payload hash, and checks its record before further page transfer or a seal step. The cursor is retired by the same operation and backend close phases that own the payload write hash cursor. A deleted and recreated key cannot supply bytes or seal the former operation, even when the new record has the same value.

The neutral regression exercises replacement between pages, before seal, and before seal of an empty payload. The independent Python SQLite oracle reproduced all three outcomes. Native Rust execution is pending. A source rejects compaction and requires re-admission. It is not yet a transport providing Layout with stable original custody from the Hub. See [the Event Log source report](package-event-log-page-source-2026-12-10.md).
