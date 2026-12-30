# Targeted local checkpoint observation

This reads the existing checkpoint directly and validates its header and full payload SHA-256 without opening a writable replica. It is local persisted evidence, not the current store head. The WAL is not replayed; a nonempty or changed WAL prevents treating this as the complete persisted state. The file may advance after this observation.

```json
{
  "checkpoint": {
    "generation": 8997,
    "paths": 1304226,
    "files": 1275951,
    "queue": 42324,
    "payload_bytes": 270857871,
    "payload_sha256": "12f0d95b1c9e20f2cb59fbc4cbdd33b8f4c2941c79141e99b7cf01c5b6ed6924",
    "signature": {
      "dev": 16777231,
      "ino": 358506367,
      "size": 270857967,
      "mtime_ns": 1798341748087969754,
      "ctime_ns": 1798341752750560476
    }
  },
  "path": "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/download-claims.ts",
  "path_id": 1234665,
  "files": {
    "operation": "put",
    "hlc": "1797767828468-000035-g1-m04",
    "flags": 51,
    "sha256": "0706f4563a48302b935b631aa2d85f479fc33466abc688c2b5475e1e1f826204",
    "bytes": 5370.0,
    "executable": false,
    "mtime_ms": 1797770729542.0276,
    "seen_ms": 1797770804314.0,
    "verified": true
  },
  "queue": null,
  "wal": {
    "before": {
      "dev": 16777231,
      "ino": 358506385,
      "size": 0,
      "mtime_ns": 1798341748243960350,
      "ctime_ns": 1798341752750575768
    },
    "after": {
      "dev": 16777231,
      "ino": 358506385,
      "size": 0,
      "mtime_ns": 1798341748243960350,
      "ctime_ns": 1798341752750575768
    },
    "unchanged": true,
    "replayed": false
  },
  "method": {
    "max_checkpoint_bytes": 314572800,
    "chunk_bytes": 1048576,
    "wall_budget_seconds": 10,
    "elapsed_seconds": 0.3042240000067977,
    "reservation": "repo tools exec --light"
  }
}
```

Captured comparison hashes:

```json
{
  "old_clone": "b0552ec4619e54534e4629ea0c15a6f910dd30712872ae118116bfd568925e8c",
  "current_42_clone": "bda5ed952c5a5684326b22ab06be51af95c68bd8e2cd18ea2d63ae4b5defadaf",
  "later_live_clone": "e57d22e01fb0b4555bb3c270d84704f6113db71f2d169de43c57a69461c1aa4a",
  "peer_sample": "0706f4563a48302b935b631aa2d85f479fc33466abc688c2b5475e1e1f826204"
}
```
