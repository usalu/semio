# BIM Railing Assemblies and Ramp Root

December 12, 2026 at 4:24 p.m. Pacific.

## Staged source

The House IFC path now stages the Cellar Stair Railing’s seven timber panels through #2100, the Main Stair railing and balusters through #2112, both ramp-hosted railings through #2124, and the Entrance Ramp root through #2126. The same writer verifies and appends the main railing and its companions in authored order. Its source cursor checks which companion the authored railing declares before admitting the next mesh. The scoped ramp source now derives two flights, three landings and seven 3D strip stations from the authored path. The body weld for those five parts is staged, with the IFC component writer still open. No live source was published.

Exact private candidate `house-bcf-rail-assemblies-and-ramp-root`, SHA-256 `6ac62e20f0c84222986c16bcddfb7f5ab7470bd775e5c89f8f2dcd435b2ba490`. Guarded inspection verified 265 source paths (`20261213T002356898Z-70540-brek59`). The collision audit parsed 250 Rust files and found zero unconditional method collisions (`20261213T002356917Z-70541-fln7d6`). The scoped Rust fixtures remain unexecuted. The current cut has no compile or production receipt.

Private stage payloads now use flat SHA-256 object names. At this cut the longest original repository-relative path was 178 characters and the longest absolute staged payload path was 232. The composer verifies the live base, predecessor and written bytes, and the guard checks the exact inventory and every object. The imported overlay reader source is hash-pinned. Its complete build path remains to be verified on an admitted worker.

## Independent geometry evidence

- The panel reconstruction matched 56 points within 1e-8 and all 84 ordered face triples in both retained exports. The authored panel uses the railing’s `m-timber` material. [Panel reconstruction](./🗑️generated/ifc-cellar-railing-infill-evidence.md)
- The [Main Stair railing oracle](./main-railing-verify.mjs) matched six posts, 58 points and 92 ordered faces in both SHA-pinned exports (`20261213T001307585Z-62987-b0uymr`). Its 35 balusters matched 280 points within 1e-8 and all 420 ordered face triples. [Baluster evidence](./🗑️generated/ifc-main-railing-baluster-evidence.md)
- Both hosted railings independently matched 106 points and 172 face triples per side, with the seven road-height stations and ten ordered posts preserved. [Hosted railing evidence](./🗑️generated/ifc-hosted-ramp-railing-evidence.md)
- The [ramp run oracle](./ramp-run-verify.mjs) matched both captures for intervals and heights (`20261213T002356895Z-70542-62b3tp`). The [ramp body oracle](./ramp-body-verify.mjs) matched all five ordered meshes (`20261213T002356895Z-70539-ydtjmb`). The mitred turn landing has 12 points and 20 faces. The other four components each have eight points and twelve faces. These checks cover retained exports and independent reconstruction.

## Capacity and remaining acceptance

At 4:23 p.m. Pacific the fleet reported zero ready, one working, eleven silent, six offline and one absent. This Mac had 3.7 GiB available disk and 29,528.81 MiB used swap. The `g1-m15` retirement marker remained present and the historical cut-holder process was alive. Heavy builds remain deferred within current admission constraints. The host-capacity CLI’s stale sampler imports still have an undeployed, separately staged repair. [Capacity and sampler evidence](./capacity-sampler-drift-1054.md)

Next are remaining ramp component occurrences through #2156, later authored systems and components, model relationships and production mounting. Full acceptance still requires the exact-cut Rust compile, fresh hosted/WASM House and all six downloads, Office, edited Demo persistence and camera/archive, same-run IFC GUID selection from BCF, registered installed Stdio, native WGPU House navigation and 3D reopen, and the full paid cold House export. The goal remains active.
