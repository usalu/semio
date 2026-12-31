# 📮️ Landing order: `locks-portion-2-stage`

Sum `6aadb9117e9f50429cc74ee283ddb5e118b64e0158a387b83070811f9ba1a92a`, 40 files. Lock files fit their manifests again, portion 2: only entries of our own crates are added

## Command, from the root of the checkout

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" locks-portion-2-stage --write
```

Dry run at 06:11:17: 0 importer(s) would break; RECEIVERS: nothing new is asked for by a changed file; dry run, nothing written.

## Receiving machines, g1-m03 among them

- RECEIVERS: nothing new is asked for by a changed file
- Readiness: tools stays | locks-portion-2-stage
- Read at 06:12:15, records first, then the machine itself.

## Roles that restart on every machine (`restarts-roles.ts`)

- no role restarts

## Files in their order

1. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/Cargo.lock`
2. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/Cargo.lock`
3. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/Cargo.lock`
4. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/Cargo.lock`
5. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/Cargo.lock`
6. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/Cargo.lock`
7. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/Cargo.lock`
8. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/Cargo.lock`
9. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.lock`
10. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/Cargo.lock`
11. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/Cargo.lock`
12. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.lock`
13. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/Cargo.lock`
14. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock`
15. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/Cargo.lock`
16. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/Cargo.lock`
17. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/Cargo.lock`
18. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/Cargo.lock`
19. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/Cargo.lock`
20. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/Cargo.lock`
21. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/Cargo.lock`
22. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/Cargo.lock`
23. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔺️stl/Cargo.lock`
24. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/Cargo.lock`
25. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/Cargo.lock`
26. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/Cargo.lock`
27. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧱️ply/Cargo.lock`
28. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/Cargo.lock`
29. changed `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/Cargo.lock`
30. changed `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🏠️home/Cargo.lock`
31. changed `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🪐️space/Cargo.lock`
32. changed `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/Cargo.lock`
33. changed `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/Cargo.lock`
34. changed `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/Cargo.lock`
35. changed `✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock`
36. changed `✏️s/🔌️plugins/➗️mathematical/🏭️bridge/Cargo.lock`
37. changed `✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock`
38. changed `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock`
39. changed `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock`
40. changed `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏭️bridge/📦️packages/🦀️rust/Cargo.lock`

## Way back

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" locks-portion-2-back-stage --write --receivers-read="roll-back of locks-portion-2-stage"
```

It puts the 40 changed files back to live's text of 06:11:17; new files stay and nobody loads them then. It fits only once the stage is live.

## Papers

- **What it changes:** 40 workspaces that refuse every build with `--locked` today, same cause as portion 1. Only entries and dependency lists of our own crates are added: 41 crates, 248 changed lists. Outside packages: 0 added, 0 removed, 0 changed in version or checksum (`lock-versions.py`).
- **Cargo's answer for each file** (`cargo metadata --locked --offline`, 31 December, by 05:23): all 40 fit; table below.
- **No sample of its own:** waived by the coordinating session on 31 December. The sample of portion 1 (epw, exit 0, 506 crates) shows that a build runs with such a lock. A lock that were still wrong would refuse as it does today.
- **Not run:** any build in these workspaces. **The cache:** by reading of the unit key a lock is not in it.

| Lock | Lines added | Cargo's answer to the new text |
|---|---|---|
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/Cargo.lock` | 12 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/Cargo.lock` | 18 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock` | 19 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/Cargo.lock` | 11 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔺️stl/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧱️ply/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🏠️home/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🪐️space/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/Cargo.lock` | 32 | fits (full proposal) |
| `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/Cargo.lock` | 18 | fits (full proposal) |
| `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/Cargo.lock` | 18 | fits (full proposal) |
| `✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock` | 12 | fits (full proposal) |
| `✏️s/🔌️plugins/➗️mathematical/🏭️bridge/Cargo.lock` | 13 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock` | 19 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock` | 18 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏭️bridge/📦️packages/🦀️rust/Cargo.lock` | 18 | fits (full proposal) |

## Tests to run on live afterwards

None named.
