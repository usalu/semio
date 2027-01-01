# BIM release r06 and Pages recovery

## Plan and Section keyboard navigation

The outline handled Ctrl, Alt and Meta navigation as plain listbox navigation, which could swallow host shortcuts. The fix lets the host receive those combinations and preserves plain navigation, IME composition and AltGraph typeahead. The controlled React/JSDOM regression demonstrated the failure against exact r05 source in run `20261231T192437225Z-7106-1fi79x`. It passed in English and German against the reviewed change in run `20261231T192507289Z-13510-ny1e1u` with 2 tests and 35 assertions. See [the outline review](bim-outline-modified-navigation-1231.md).

Release r06 adds the reviewed outline fix on top of r05. Run `20261231T192603573Z-24809-7gv202` verified all 98 release preimages. The r06 review is `2a279c69cff404baf5194c539f3c4ceeb895da8da3a3d15e7d344f3ea4544d76` and the selection is `2b48fb278910915db7c3e6c11fe3b8247e3c08acd0d42c1e7231baad390c6938`. Continuation `20261231T192622626Z-28431-h9i3vb` owns the handoff. The original resolver and verifier remained active during the selection change.

## Pages release recovery

Package receipts, upgrade proofs and pending visual reviews include the exact reviewed Pages baseline. A rebind reuses the native build for unchanged source and keeps matching browser and speed checkpoints. The artifact and evidence rules refuse receipts copied from a foreign baseline. See [the baseline and rebind report](bim-pages-baseline-and-release-r05-1231.md) for red and green test runs.

The upgrade runner previously used a fixed port. Run `20261231T192557514Z-23615-u8lahp` reproduced the collision with an occupied listener and passed 18 tests with 106 assertions after the change. The child host binds an ephemeral loopback port and sends readiness over its own IPC channel, with checks for child PID, root, address and port. The runner reaps failed and silent child processes. The strict transport rehearsal `20261231T192543141Z-20820-whhwmg` then authenticated the host for both actual historical cohorts, verified 1,343 and 1,346 retained assets respectively, checked the pinned old roots, and fetched the retained ranges before and after the simulated switch to a sealed fixture. This did not execute a browser upgrade of the real candidate.

The 89-file browser-suite identity is now `4da1be03c56d4407185c6c2bd1461299b10a696f013cc427466d1bb0ecd83e82`. The current Pages baseline remains `92db643b435c7863605e409ff810d56bb7b22a3bb77635d63eb4e8d3801823a3`.

## Release status

Tile-cover Cargo update `20261231T191835069Z-33715-pdz5re` is live and waiting on host capacity at 249 of 254 native workspaces. No native stage result or canonical candidate source receipt has been issued. The guarded native build, mounted browser acceptance, speed measurements, bilingual upgrade, visual checks and local Pages installation are pending. The Pages checkout has received no new build.
