# 📮️ Landing order: `locks-portion-3-stage`

Sum `be4ff4576e59807ca53324907a1d67651badfc6e4a1951f44309da1b0964a5d4`, 40 files. Lock files fit their manifests again, portion 3: only entries of our own crates are added

## Command, from the root of the checkout

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" locks-portion-3-stage --write
```

Dry run at 06:12:25: 0 importer(s) would break; RECEIVERS: nothing new is asked for by a changed file; dry run, nothing written.

## Receiving machines, g1-m03 among them

- RECEIVERS: nothing new is asked for by a changed file
- Readiness: tools stays | locks-portion-3-stage
- Read at 06:13:14, records first, then the machine itself.

## Roles that restart on every machine (`restarts-roles.ts`)

- no role restarts

## Files in their order

1. changed `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock`
2. changed `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock`
3. changed `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock`
4. changed `✏️s/🔌️plugins/🌊️flow/🏭️bridge/Cargo.lock`
5. changed `✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock`
6. changed `✏️s/🔌️plugins/🌿️vcs/🏭️bridge/Cargo.lock`
7. changed `✏️s/🔌️plugins/🎞️animate/🏭️bridge/Cargo.lock`
8. changed `✏️s/🔌️plugins/🎪️demonstrator/🏭️bridge/Cargo.lock`
9. changed `✏️s/🔌️plugins/🎬️sequence/🏭️bridge/Cargo.lock`
10. changed `✏️s/🔌️plugins/🏗️fem/🏭️bridge/Cargo.lock`
11. changed `✏️s/🔌️plugins/🏛️architect/🏭️bridge/Cargo.lock`
12. changed `✏️s/🔌️plugins/🏭️process/🏭️bridge/Cargo.lock`
13. changed `✏️s/🔌️plugins/💠️lowpoly/🏭️bridge/Cargo.lock`
14. changed `✏️s/🔌️plugins/💡️reasoning/🏭️bridge/Cargo.lock`
15. changed `✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock`
16. changed `✏️s/🔌️plugins/📐️cad/🏭️bridge/Cargo.lock`
17. changed `✏️s/🔌️plugins/📖️playbook/🏭️bridge/Cargo.lock`
18. changed `✏️s/🔌️plugins/📜️imperative/🏭️bridge/Cargo.lock`
19. changed `✏️s/🔌️plugins/📸️remodel/🏭️bridge/Cargo.lock`
20. changed `✏️s/🔌️plugins/🔋️energy/🏭️bridge/Cargo.lock`
21. changed `✏️s/🔌️plugins/🕸️dag/🏭️bridge/Cargo.lock`
22. changed `✏️s/🔌️plugins/🖍️draw/🏭️bridge/Cargo.lock`
23. changed `✏️s/🔌️plugins/🖨️raster/🏭️bridge/Cargo.lock`
24. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🏭️bridge/Cargo.lock`
25. changed `✏️s/🔌️plugins/🗒️note/🏭️bridge/Cargo.lock`
26. changed `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock`
27. changed `✏️s/🔌️plugins/🧱️block/🏭️bridge/Cargo.lock`
28. changed `✏️s/🔌️plugins/🪐️space/🏭️bridge/Cargo.lock`
29. changed `✏️s/🔌️plugins/🪵️sourcing/🏭️bridge/Cargo.lock`
30. changed `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/Cargo.lock`
31. changed `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/Cargo.lock`
32. changed `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/Cargo.lock`
33. changed `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/Cargo.lock`
34. changed `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/Cargo.lock`
35. changed `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/Cargo.lock`
36. changed `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/Cargo.lock`
37. changed `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/Cargo.lock`
38. changed `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/Cargo.lock`
39. changed `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/Cargo.lock`
40. changed `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock`

## Way back

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" locks-portion-3-back-stage --write --receivers-read="roll-back of locks-portion-3-stage"
```

It puts the 40 changed files back to live's text of 06:12:25; new files stay and nobody loads them then. It fits only once the stage is live.

## Papers

- **What it changes:** 40 workspaces that refuse every build with `--locked` today, same cause as portion 1. Only entries and dependency lists of our own crates are added: 120 crates, 400 changed lists. Outside packages: 0 added, 0 removed, 0 changed in version or checksum (`lock-versions.py`).
- **Cargo's answer for each file** (`cargo metadata --locked --offline`, 31 December, by 05:23): all 40 fit; table below.
- **No sample of its own:** waived by the coordinating session on 31 December. The sample of portion 1 (epw, exit 0, 506 crates) shows that a build runs with such a lock. A lock that were still wrong would refuse as it does today.
- **Not run:** any build in these workspaces. **The cache:** by reading of the unit key a lock is not in it.

| Lock | Lines added | Cargo's answer to the new text |
|---|---|---|
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock` | 54 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock` | 26 | fits (full proposal) |
| `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock` | 19 | fits (full proposal) |
| `✏️s/🔌️plugins/🌊️flow/🏭️bridge/Cargo.lock` | 30 | fits (full proposal) |
| `✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock` | 81 | fits (full proposal) |
| `✏️s/🔌️plugins/🌿️vcs/🏭️bridge/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/🎞️animate/🏭️bridge/Cargo.lock` | 33 | fits (full proposal) |
| `✏️s/🔌️plugins/🎪️demonstrator/🏭️bridge/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/🎬️sequence/🏭️bridge/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/🏗️fem/🏭️bridge/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🏛️architect/🏭️bridge/Cargo.lock` | 32 | fits (full proposal) |
| `✏️s/🔌️plugins/🏭️process/🏭️bridge/Cargo.lock` | 18 | fits (full proposal) |
| `✏️s/🔌️plugins/💠️lowpoly/🏭️bridge/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/💡️reasoning/🏭️bridge/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/📐️cad/🏭️bridge/Cargo.lock` | 18 | fits (full proposal) |
| `✏️s/🔌️plugins/📖️playbook/🏭️bridge/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/📜️imperative/🏭️bridge/Cargo.lock` | 32 | fits (full proposal) |
| `✏️s/🔌️plugins/📸️remodel/🏭️bridge/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🔋️energy/🏭️bridge/Cargo.lock` | 12 | fits (full proposal) |
| `✏️s/🔌️plugins/🕸️dag/🏭️bridge/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/🖍️draw/🏭️bridge/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🖨️raster/🏭️bridge/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🏭️bridge/Cargo.lock` | 18 | fits (full proposal) |
| `✏️s/🔌️plugins/🗒️note/🏭️bridge/Cargo.lock` | 19 | fits (full proposal) |
| `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock` | 123 | fits (full proposal) |
| `✏️s/🔌️plugins/🧱️block/🏭️bridge/Cargo.lock` | 43 | fits (proposal with switched-on optional dependencies) |
| `✏️s/🔌️plugins/🪐️space/🏭️bridge/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🪵️sourcing/🏭️bridge/Cargo.lock` | 32 | fits (full proposal) |
| `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/Cargo.lock` | 16 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/Cargo.lock` | 58 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/Cargo.lock` | 62 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/Cargo.lock` | 90 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/Cargo.lock` | 57 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/Cargo.lock` | 84 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/Cargo.lock` | 105 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/Cargo.lock` | 84 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock` | 95 | fits (full proposal) |

## Tests to run on live afterwards

None named.
