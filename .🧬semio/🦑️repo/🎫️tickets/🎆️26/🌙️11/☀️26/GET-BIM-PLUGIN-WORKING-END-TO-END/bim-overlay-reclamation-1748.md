# Private overlay reclamation on g1-m15

The failed browser publisher's own overlay was already absent. Two older private overlays on the same local build volume each contained a single physical workspace and had stale recorded owners. Initial allocated-size estimates were 2,439,780 KiB and 2,441,448 KiB. APFS clone sharing made these upper bounds on host reclamation.

The fleet collector dry run, request `121795913f49`, timed out without a result within its 60-second wait. It was issued in dry-run mode. Local cleanup used the repository's exact snapshot owner lease and the registered land overlay removal function, one overlay at a time. Both operations checked the recorded owner, stale status, device and inode, physical workspace, age, nested mounts, and open files. The filesystem checks were repeated while the private overlay lease was held.

| Overlay | Device | Inode | Receipt | Observed host free-space delta | Observed overlay-volume free-space delta |
| --- | ---: | ---: | --- | ---: | ---: |
| `o-ca93a4fe7cd0` | 16777294 | 36817964 | `20261210T174519016Z-53042-7yzw5c` | 851,042,304 B | 850,898,944 B |
| `o-c4e9d4fc1c5f` | 16777294 | 43209993 | `20261210T174806284Z-54420-c3fc1t` | 1,697,366,016 B | 1,747,263,488 B |

Both native operations exited successfully. Their before-and-after samples total 2,548,408,320 B of observed host free-space movement. Concurrent maintenance makes these deltas observational.

At 17:48 UTC the Warden still rated disk hard, with host free space subsequently reaching 22,656,192,512 B, memory pressure normal, and measured swap-out at zero. Rust compaction was still waiting for its image lease. The registered Stdio replay continued to wait for its ordinary disk gate. Current Browser and Native acceptance still required ordinary admission.

The repository collector should surface why a candidate is protected and separate estimated reclaimable bytes from measured physical results. A dry-run response, exact storage-vault scope, and owner-retirement evidence should precede deletion. See also [the overlay ownership audit](browser-failed-publisher-overlay-1741.md).
