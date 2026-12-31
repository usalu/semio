# 📮️ Landing order: `locks-portion-1-stage`

Sum `a78467f5a758a4e781fe4c2097f8b1911d4fd6081b555c1e9d9bd04ead17cbd3`, 40 files. Lock files fit their manifests again, portion 1: only entries of our own crates are added

## Command, from the root of the checkout

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" locks-portion-1-stage --write
```

Dry run at 05:50:31: 0 importer(s) would break; RECEIVERS: nothing new is asked for by a changed file; dry run, nothing written.

## Receiving machines, g1-m03 among them

- RECEIVERS: nothing new is asked for by a changed file
- Readiness: tools stays | locks-portion-1-stage
- Read at 05:50:33, records first, then the machine itself.

## Files in their order

1. changed `✏️s/🔌️plugins/🀄️wfc/Cargo.lock`
2. changed `✏️s/🔌️plugins/🏗️fem/Cargo.lock`
3. changed `✏️s/🔌️plugins/📕️norm/Cargo.lock`
4. changed `✏️s/🔌️plugins/🗄️stdio/Cargo.lock`
5. changed `✏️s/🔌️plugins/🧱️block/Cargo.lock`
6. changed `✏️s/🧑‍💻dev/🌊️flow/Cargo.lock`
7. changed `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/Cargo.lock`
8. changed `✏️s/🧑‍💻dev/💡️services/Cargo.lock`
9. changed `✏️s/🧑‍💻dev/📐️cad/Cargo.lock`
10. changed `✏️s/🧑‍💻dev/🔱️trinity/🪆️graph/📦️packages/🦀️rust/Cargo.lock`
11. changed `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock`
12. changed `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`
13. changed `🧰️framework/🛍️products/💻️os/🎚️config/🏭️bridge/Cargo.lock`
14. changed `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock`
15. changed `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.lock`
16. changed `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.lock`
17. changed `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.lock`
18. changed `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.lock`
19. changed `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.lock`
20. changed `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock`
21. changed `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock`
22. changed `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.lock`
23. changed `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock`
24. changed `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.lock`
25. changed `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock`
26. changed `✏️s/🔌️plugins/🎪️demonstrator/🗿️artifacts/🎪️playground/Cargo.lock`
27. changed `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.lock`
28. changed `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.lock`
29. changed `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.lock`
30. changed `✏️s/🔌️plugins/💡️reasoning/🗿️artifacts/🔌️wires/Cargo.lock`
31. changed `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.lock`
32. changed `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock`
33. changed `✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/Cargo.lock`
34. changed `✏️s/🔌️plugins/📜️imperative/🗿️artifacts/📜️procedure/Cargo.lock`
35. changed `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🪆️content/🧿️semio/📦️packages/🦀️rust/Cargo.lock`
36. changed `✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/Cargo.lock`
37. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/☁️las/Cargo.lock`
38. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/⚡️idf/Cargo.lock`
39. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/Cargo.lock`
40. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/Cargo.lock`

## Way back

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" locks-portion-1-back-stage --write --receivers-read="roll-back of locks-portion-1-stage"
```

It puts the 40 changed files back to live's text of 05:50:31; new files stay and nobody loads them then. It fits only once the stage is live.

## Papers

- **What it changes:** 40 workspaces refuse every build with `--locked` today, because crates changed their manifests after 28 December and the lock files did not follow (`relock.py` last ran on 28 December, 07:52). Only entries and dependency lists of our own crates are added: 63 crates, 305 changed lists. Outside packages: 0 added, 0 removed, 0 changed in version or checksum (counted separately with `lock-versions.py`).
- **Cargo's answer for each file** (`cargo metadata --locked --offline`, 31 December, by 05:23): all 40 fit; table below. Every base was compared with live again at the making of this stage; none had moved.
- **Sample on a worker:** `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw`, crate `semio-s-artifact-stdio-epw-schema`, type check with `--locked` on g1-m17. Exit 0, 506 crates checked, 05:47 to 05:54; log `🗑️generated/carried-lock-1-epw-lib.log`. That workspace refused before (Cargo, 05:23).
- **The cache:** by reading of the unit key (lean-builds, TypeScript side) a lock is not in it; nothing becomes stale. lean-builds and remote-exec have the list.
- **Not run:** builds of the other 39 workspaces. A fitting lock lets a build begin; it does not say that the code compiles.

| Lock | Lines added | Cargo's answer to the new text |
|---|---|---|
| `✏️s/🔌️plugins/🀄️wfc/Cargo.lock` | 5 | fits (one line) |
| `✏️s/🔌️plugins/🏗️fem/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/Cargo.lock` | 43 | fits (proposal with switched-on optional dependencies) |
| `✏️s/🔌️plugins/🗄️stdio/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🧱️block/Cargo.lock` | 13 | fits (full proposal) |
| `✏️s/🧑‍💻dev/🌊️flow/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/Cargo.lock` | 73 | fits (full proposal) |
| `✏️s/🧑‍💻dev/💡️services/Cargo.lock` | 74 | fits (full proposal) |
| `✏️s/🧑‍💻dev/📐️cad/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🧑‍💻dev/🔱️trinity/🪆️graph/📦️packages/🦀️rust/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock` | 33 | fits (full proposal) |
| `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock` | 14 | fits (full proposal) |
| `🧰️framework/🛍️products/💻️os/🎚️config/🏭️bridge/Cargo.lock` | 5 | fits (one line) |
| `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock` | 12 | fits (full proposal) |
| `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.lock` | 32 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.lock` | 16 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.lock` | 19 | fits (full proposal) |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock` | 16 | fits (full proposal) |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock` | 21 | fits (proposal with switched-on optional dependencies) |
| `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.lock` | 30 | fits (full proposal) |
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock` | 19 | fits (full proposal) |
| `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock` | 1 | fits (one line) |
| `✏️s/🔌️plugins/🎪️demonstrator/🗿️artifacts/🎪️playground/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.lock` | 34 | fits (full proposal) |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.lock` | 34 | fits (full proposal) |
| `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.lock` | 32 | fits (full proposal) |
| `✏️s/🔌️plugins/💡️reasoning/🗿️artifacts/🔌️wires/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.lock` | 19 | fits (full proposal) |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/📜️imperative/🗿️artifacts/📜️procedure/Cargo.lock` | 32 | fits (full proposal) |
| `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🪆️content/🧿️semio/📦️packages/🦀️rust/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/☁️las/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/⚡️idf/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/Cargo.lock` | 17 | fits (full proposal) |

## Tests to run on live afterwards

None named.
