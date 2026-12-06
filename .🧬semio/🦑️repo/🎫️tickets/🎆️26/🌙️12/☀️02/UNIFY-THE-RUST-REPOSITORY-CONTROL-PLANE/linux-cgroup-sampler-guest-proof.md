# Linux guest cgroup and extracted sampler proof

On 2026-12-05 an isolated aarch64 Linux guest booted the existing ticket kernel and minimal initramfs under a normal 1,024 MiB host admission (guest 768 MiB, two CPUs). The guest mounted its own cgroup v2 filesystem: `cgroup.controllers` included `memory`; enabling it, creating a private child and setting its memory limit succeeded. The guest was shut down and the private sibling process was killed and reaped. This did not alter host cgroups.

The externally linked `semio_framework_capacity_sampling` Rust crate sampled the actual `/proc` and cgroup files. Before limiting, `/proc/meminfo` reported 733,932 KiB total and 628,836 KiB available; the sampler reported 716 MiB total and 610 MiB available. The private parent was limited to 256 MiB and its nested child to 128 MiB. A sibling touched 160 MiB of private anonymous memory. The child sampled **128 MiB total and 89 MiB available**, while subsequent independent kernel reads reported child current 6,598,656 bytes and parent current 175,153,152 bytes. Thus the child determines the smallest ceiling but its parent determines available room. The limits and charges were physically enforced by Linux, not simulated.

The independent counters are read after the sampler, while the process remains live; a 2 MiB tolerance accounts for changing charges and integer rounding. A first strict comparison of sequential readings differed by 1 MiB, demonstrating why exact equality would be invalid. The fixture verifies the binding parent is below 100 MiB and the 128 MiB total; it does not assert OOM behavior, v1, or Windows. The existing nine neutral synthetic cases remain useful for unusual missing counters and large integers.

Run `repo --lang=en capacity run --memory=1024 -- repo --lang=en tools exec --light python -- <ticket>/build-linux-cgroup-sampler.py`. The witness compiles the live crate source directly with pinned aarch64-musl rustc and existing dependency rlibs, then boots the ticket-owned guest. This is a leaf source proof, not a released CLI qualification. Serial output: `🗑️generated/routes/linux-cgroup-sampler.log`; actor SHA-256 `d223c121747036a6e6d42fd51d9fcbfe7c428fad33ac27c3cb472901199ec6bb`; serial SHA-256 `248e14f1d6f01e2cdb4c1cfeb1e56e67331c34b89ec4bb16a371bb80aaa6834a`.

Physical source hashes observed after the run:

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🦀️.rs`: `86d4fcf8eddd559dbd78f99ac6a6279b32c43b31b266752d47c7f9062ae46f0a`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🐧️linux/🦀️.rs`: `b0d7f21befdf2116fe680bb0a854a05d0155caec2cd727664368f58dcb56bf5d`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🐧️linux/🧱️memory/🦀️.rs`: `657fa8f0979863018530275996696a2ebd361e0d20b5285bbf14fdf788c3df48`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪞️profile/🦀️.rs`: `16c7b2343bfa941ae4df5390d7c05dd6460f29bdc70a58670f0730fb1644fe12`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json`: `a298f14bb1223b53f3b23cd6b3957f742a949d5f6bad34108c6dd50cc69ad6ce`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json`: `6ee5eca01644c1e0bdbc48185321497a5674059f0ff5ab3a2c90cc72463e6ccb`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/UNIFY-THE-RUST-REPOSITORY-CONTROL-PLANE/linux-cgroup-guest-probe.rs`: `6f73dfedacc8abcb6ab4b1b4a6e7c6408074fd7af364f6a9dfef9a422fde2052`
