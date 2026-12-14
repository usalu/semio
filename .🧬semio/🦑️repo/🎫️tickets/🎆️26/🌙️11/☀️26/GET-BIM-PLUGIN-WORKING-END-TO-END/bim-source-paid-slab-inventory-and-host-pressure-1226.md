# Source-funded BIM slab inventory and holed mesh preparation

## Exact candidate

Private stage `zfh-house-bcf-slab-inventory-and-linked-nodes`, 104 paths, inventory SHA-256 `d2e0dc21f6d35535404d9d39e15997aeeb702073335cb6136658d3f452d7508b`. Integration verified staged ancestors and live preimages, preserved both retained source cuts and peer changes, and left the shared product tree and retirement marker untouched.

- The slab type driver now traverses the source inventory and retains the issued type and optional layer-set pair before retiring its temporary state. Independent reconstruction matched the 21 historical source-funded House IFC rows #292–312. Ceiling type rows #313–323 are the next recorded family. Slab relationship and mounted export remain unfinished.
- The hole-bridge search now refines the source-bound ray using the warm angular selection, then materializes both original cyclic node lists with exact mesh point identities and capacity for the two bridge duplicates. Bridge mutation, the existing paid ear-clipper, and emitted triangles still need to be connected before claiming a holed body.
- Four language-neutral bridge cases live in `ifc-hole-bridge-cases.json`. The separate `verify-ifc-hole-bridge-cases.mjs` validated ray misses, exact vertices, a winning reflex node, and the first-node tie rule using Three.js line-plane intersection and `robust-predicates`, `20261212T122432227Z-96904-a48apz`. This ran the external fixture oracle. The staged Rust tests have yet to consume these four additional cases or execute the House regression.
- Final composition `20261212T122553535Z-98276-mir6m9`, guard `20261212T122600484Z-98401-6k1wxe`, and 91-file Rust syntax and duplicate-method AST audit `20261212T122600474Z-98400-28o2g5` passed. No compiler or end-to-end job ran.

## Host pressure and recovery

- Origin `g1-m15` remained retired when read directly in `20261212T122127440Z-94003-cknfn7`. The existing two-cut hold returned its live managed session handle again at 12:25 UTC. The latest full worker view this work used had zero ready workers. No files were removed and no peer processes were stopped.
- APFS available space fell to about 163 MB at 12:22, recovered to about 7.72 GB, and dropped to about 253 MB at 12:25. The repo and macOS data volume used the same device, while the replica store was a different device with about 128.5 GB available. The read-only audit found no verified, safely reclaimable project item. The managed cache image allocations matched the prior sampled values.
- The VM volume contained 29 swapfiles with 30,601,641,984 bytes allocated at 12:22 and 12:25. This sustained VM allocation reduces disk headroom, but its identical size during the free-space swings leaves their cause unresolved. `fseventsd` led resident memory at 2,658 MiB in `20261212T122237686Z-95182-b9iihd`. The 12:25 warden reported `danger`, pressure `warn`, `hold=true`, 3,859 MiB available and 28,677 MiB of swap in use. These samples do not establish the original application-pause trigger.
- Durable infrastructure work remains host-specific admission that gates both heavy work and their output volumes, bounded watcher queues with generated output excluded, lightweight process and swap telemetry around warden alarms, and explicit custody for retained cuts and managed caches. The guarded admission recovery code from the previous checkpoint remains private and needs verified deployment.

## Acceptance still open

Latest hosted/WASM House and all six downloads, Office, edited Demo/camera/archive, freshly generated same-cut BCF-to-actual-IFC GUID selection, the registered Stdio executable, native WGPU House Plan/World/Storeys/Cmd+Shift+W and reopen 3D, and an actual cold source-funded whole House export all need current runtime evidence. There is no reliable finish estimate while full cold source coverage and build admission remain unresolved.
