Mesh follow-up, gate 43. Apply AFTER both `unread-is-not-free` (the census judges an empty whole-machine listing) and `mesh-without-host` (gate 42). Until then `apply.sh` cannot check: `🧪️tests/🔌️commands.test.ts` comes with `mesh-without-host`.

- `emergencyCoveredV1`: a listing without `covers` covers nothing; test stand-ins say what they cover.
- The empty-listing checks left the emergency and build-outputs modules.
- The port `open` of `meshImagePortsV1` is deleted (it read a failed `lsof` as "nobody"). Search for `ports.open(` in the product finds only the emergency listing port.
- `MeshServiceProbeV1` names `unknown` once.
- `emergencyCollectV1`: unlisted mounts or attached images answer `mesh.emergency-attachments-unknown` (EN/DE), unread open files or leases their own notices; `mesh.emergency-held` only for a real holder or change.

Run in a copy with sweep + mesh-without-host + this: all mesh test files, 257 pass, 0 fail (the former 7 reds are gone).

`reverts-live.py`: all hits are intended rewrites of lines of holder-shared-mesh-2, mount-unknown and mesh-without-host (covers required, attachment notices, `open` port, probe type, gate 43, `listedV1` in test stand-ins, `nested` kept on the same lines).
