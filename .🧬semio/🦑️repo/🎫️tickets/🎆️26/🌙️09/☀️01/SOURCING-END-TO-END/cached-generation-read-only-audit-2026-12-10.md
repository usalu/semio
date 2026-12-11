# Cached Generation Read-Only Audit — 2026-12-10

The 6082 native fallback used shared prototype modules and runtime. Read-only calls to the current activation digest and installed-byte owners, with the prototype font, returned:

| Component | Support-qualified digest | Receipt digest | Match | Installed transformed bytes |
| --- | --- | --- | --- | --- |
| sourcing | `1b41a0347538c39b31dafde613543a7bee6d7990d757951cd458ce8ac4d1d735` | `f43fb27b211d63ff10948e51219b4532c89513669be96c6ece04fccecbf68613` | no | host |
| beams | `9864a2a12195852ff28c0230cbeb5cc24b47b8a65b5b7000c31c934b27902431` | `d8b6a0de84b75df8bf3c6e9b97d2b5e7812ac93f6d0315549446a041a2cf6298` | no | match |
| slabs | `b2ed640c727ba4ea183d023a80ccf8cf4db41a6ea0c510a5e4b40956a48b03a9` | `2c8c8a89a1c8cfb7cf6700c2c8428d6be325a51ffd5fa2ebd450d7304c393d47` | no | match |
| windows | `1e05629de0c7aaba3cd6d32c8ede338fe7482c8720d2dcdf7aa29bacbef06e77` | `adef345d52514a6258825d5b48a92207b1646e9bd4acbe4ce7d2654997bda968` | no | mismatch |

Shared mode checks the raw package or the support-qualified digest against its owned receipt and then checks installation metadata and transformed bytes. These observations explain the three refusal responses, not their historical cause; concurrent activity can change them after the probe.

The prior instance at `instances/48764fda7a1480f4/sourcing` has all four module-only digests equal to its own receipt, and all three installed transformed byte checks pass. This does not establish a current authenticated lease, current source, or authority to adopt that instance.

`repo dev playground sourcing react prototype` is the normal managed recovery: its non-cut serving path checks activation freshness, rebuilds unprepared components as needed, reactivates and seeds a claimed per-owner instance. Its received cut path requires a published receipt and checks the seeded Sourcing instance before readiness.

`repo dev playground sourcing react prototype --serve-existing` is accepted in the request schema although absent from CLI help. The React branch requires the published playground catalog and session, staged modules and fonts. It calls activation without a required set, then claims and seeds its own instance. Activation recomputes qualified hashes from staged artifacts and publishes healthy extension installations and the receipt. With the default stale policy, a stale or unattested host refuses; non-host stale, unattested or incomplete components are logged and excluded, so success does not prove all four were included. This path does not invoke component compilation or the normal renderer prerequisite producers; missing prerequisites may fail. Require four exact receipt rows and browser checks. It can write managed shared publication and is not a read-only launch of the old instance. No supported command directly adopting the old instance was established.

The earlier ticket audit `restart-miss-reasons-cutac.md` recorded near-cold recompilation across source cuts despite byte-identical Rust source: 28 same-key units produced changed outputs without observed canonical convergence; 597 of 599 further changed-key misses cascaded through extern digests, with two path-sensitive source/root keys still requiring investigation. These historical observations do not prove the current run's precise miss causes.
