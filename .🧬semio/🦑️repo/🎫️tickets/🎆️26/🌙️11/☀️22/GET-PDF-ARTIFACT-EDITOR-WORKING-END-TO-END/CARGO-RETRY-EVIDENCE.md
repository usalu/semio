# Cargo Retry Reclamation Evidence

The PDF Cargo log records an ENOSPC followed by a reclamation target of `u64::MAX` bytes and eviction of the just-failed lane `p38f19`. The native Cargo session hook passed `u64::MAX` to its retry collection after `with_lane_retention` had released the lane. Thus the collector could never satisfy its target and saw the warm lane as idle.

The retry and collection now run inside the lane-retention body, keeping its holder alive until the retries finish. The collection target is the existing critical-host policy, 8 GiB. Normal collection still applies its holder checks and stops when the target is met.

A lightweight source integration regression (`🧪️cargo-retry.py`) failed before the change and passed afterward (runs `20261209T133408405Z-83660-ij0jbu` and `20261209T133429427Z-84264-coeb0i`). This is a structural check of call scope and policy, not an end-to-end ENOSPC test. A syntax check was cancelled while waiting for machine capacity. No native build or rebuilt repo executable was run, so compilation and real disk-pressure recovery remain unverified.
