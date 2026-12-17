# Directory Capacity Gate

Removed the restored test-image sweep import, image-specific admission loop and obsolete sweep type from the host-capacity gate. The host sample, queue, warden and blockers logic remain intact; the existing gate contract is byte-identical to the validated pinned directory version. Every relative gate import resolves.

Focused Bun blockers run `20261216T081706385Z-22487-0o656a` loaded the gate and passed five of six cases, including real waiting and growth progress. Its independent fixture `upgrade-47 zr6k3sws4agl` failed because `hostBlockersV1` returned no blockers where three were expected; blocker selection was not modified in this repair.
