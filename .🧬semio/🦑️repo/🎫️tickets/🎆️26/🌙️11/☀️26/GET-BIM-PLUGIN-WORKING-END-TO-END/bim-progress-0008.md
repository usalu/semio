# BIM acceptance checkpoint at 00:08 UTC

## Locked IFC graph

Outer stage `20261211T000415790Z-54471-6qym5a` and nested Cargo `20261211T000600673Z-55455-8eychk` both exited zero. Independent receipt `20261211T000640639Z-55842-ch8cc4` verified the exact staged IFC development edge, enabled viewer testkit and overlay cleanup. Cargo reported 257 workspace members and 1,026 resolved packages. The viewer reaches 995 package IDs in that graph after excluding downstream dev edges. This metadata graph does not establish an exact number of compiled units or writable bytes.

## Actual parity test

Run `20261211T000757173Z-56418-e0rzo2` was admitted with a 1,024 MiB outer reservation and was building the real overlay at 00:08:13. It selects only `identity_sink_matches_emitted_house_in_both_schemas` from the exact 23-file lock-corrected stage, using the shared prototype store, locked offline Cargo and one requested Cargo job. Host free space was 27,879,710,720 bytes and Rust free space was 13,898,436,608 bytes at that checkpoint. The actual Rust compile and test remain pending. [Native disk admission review](ifc-viewer-metadata-disk-admission-0006.md)

## Parallel acceptance

The active b915 launcher remains selected. At 00:05:36 headroom was 1,601 MiB and the earlier installer had progressed from admission wait to plan. The exact browser publisher still requires its own 2,048 MiB ordinary grant before independent browser capacity. The native House and registered Stdio replay remain open. No alternate Rust shard was mounted at the active Rust paths. The fleet endpoint was still unavailable at the recheck with a call closed without status. This Mac's fleet daemon had restarted under PID 46573 but still ran coordinator-listed stage 68684e.

The stage completed its mirror in 85.3 seconds and entered the actual compiler lane `pef482`. Ordinary Cargo run `20261211T000947217Z-57059-bg4hik` received one compiler job token and a 1.0 GiB compiler-unit budget. Cargo explicitly uses the jobserver's token count rather than the command-line `-j`. The cache owner reclaimed 1.8 GiB from a recorded idle lane and 65.1 MiB from idle incremental sessions. Independent sample `20261211T001006245Z-57546-5kosfg` showed both owners still running, 23 compile-start lines and 14,797,762,560 Rust bytes free. The exact test assertion has not run yet.
