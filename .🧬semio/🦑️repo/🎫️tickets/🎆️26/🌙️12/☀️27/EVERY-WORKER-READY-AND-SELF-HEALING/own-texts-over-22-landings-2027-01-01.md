# 🧺️ Did one of the 22 landings go over somebody's own text? (1 January 2027, 02:50)

## Answer
**Own texts were hit, and nearly all were joined, not lost. One manifest on g1-m20 lost seven own lines, and four lock files (g1-m21, g1-m11) lost one or two names each. All of these are secured. 73 texts above 1 MiB could not be judged.**

Full table, one line per text (Mac, time, landing, sum, secured, judgement): `set-aside-by-22-landings-2027-01-01.tsv`.

## Count
| | Texts |
|---|---|
| set aside since 31 December, 12:00, all Macs that answered | 1,646 |
| on one of the 239 paths of the landings | 657 |
| of them in no journal | 631 |
| joined: every own line is in the file there today | 378 |
| no own line (holds only lines that were published) | 164 |
| **part missing today** | **16** |
| above 1 MiB, the gate does not read them | 73 |

Set aside AFTER a landing does not mean BY it: many were set aside hours later by other events on the same path. The table gives the time and the landing that has the path.

## What is missing today
| Mac | File | Texts | What nobody else has | Last set aside |
|---|---|---|---|---|
| **g1-m20** | `🌎️hub/Cargo.toml` | 5 | seven members below `🧩️compositions/🀄️wfc` (the folder itself, bitmap, grid2d, grid3d and others; the first text has eleven). Those I looked at exist on g1-m20 since 30 December and live does not have them. The file there equals live since 23:27 | 31 Dec 23:16:42, a0ea62e922e6 |
| g1-m21 | `Cargo.lock`, `✏️s/🧑‍💻dev/💡️services/Cargo.lock`, `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/Cargo.lock` | 9 | the package `semio-renderer-wgpu-media-transfer` | 31 Dec 23:26:36 |
| g1-m11 | `Cargo.lock` | 2 | the package `semio-plugin-instance-archive-reference` | 31 Dec 19:13:17 |

- g1-m20: set aside five times between 17:54 and 23:16, so somebody or something there put the lines back each time. All five are long after the landing `hub-lists-no-moved-apps` (13:41:28); they came with other events on that path. Whether the author took live's text on purpose at 23:27 is not known.
- Lock files can be made again once the own manifest is in place. The own manifests behind them were not looked at here.

## Not judged
- 73 texts above 1 MiB in four files: `🌎️hub/Cargo.lock`, `✏️s/Cargo.lock`, `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`, and three texts of `🔣️taxonomy.json` (two on g1-m08, one on g1-m02). They lie on the Macs; the larger reading is a permission that waits for the user.
- Not answering: g1-m04, g1-m09, g1-m13, g1-m19.
- The other 744 texts that no journal knows lie on paths outside the 22 landings; not judged, not secured here.
- "Joined" is judged by lines: every line of its own is there. It does not say that the joined file builds.

## Can something be cleared today?
No. The sync (program of the Macs, commit d9a463a0f42) removes set-aside texts only after 14 days and only when a journal has published the same content. The emergency clearing of the mesh waits two days and asks for the same proof. Nothing was moved, taken back or cleared by this look.

Secured: `~/.local/share/semio/set-aside-secured/<Mac>/<sum>`, path and round beside each; 540 different texts. Tools: `set-aside-secure.py`, `set-aside-judge.py`.

# Case by case (03:05)

| Mac, file | Package or lines | In the file there now | Manifest that needs it there | Verdict |
|---|---|---|---|---|
| g1-m21, root `Cargo.lock` | `semio-renderer-wgpu-media-transfer` | the package itself yes (live has it too); as a dependency of `semio-renderer-wgpu-program-bridge` no | yes, `🪢️program-bridge/…/Cargo.toml`, written 31 Dec 20:23:40, own text, names it | **still lacking it** (the dependency line) |
| g1-m21, `✏️s/🧑‍💻dev/💡️services/Cargo.lock` | the same | no, neither package nor line; file equals live | the same manifest | **still lacking it** |
| g1-m21, `…/🌍️gis/💡️services/Cargo.lock` | the same | no; equals live | the same manifest | **still lacking it** |
| g1-m11, root `Cargo.lock` | `semio-plugin-instance-archive-reference` | no | the crate's folder is not there any more; the manifest of `semio-plugin-instance-app`, written 31 Dec 19:21:52, does not name it | **nothing to give back** (inferred: the author gave up the crate; its later text of 19:40:10 does not name it either) |
| g1-m20, `🌎️hub/Cargo.toml` | seven members below `🀄️wfc` | no; equals live since 23:27 | the crates I looked at are there | **still lacking it** |

## g1-m20: what set it aside
Not the landing of 13:41. The file went back and forth on live: the hub sent `f2855a862a06` (13:41, 13:43, 14:47, 17:52, 20:11, 21:14, 23:27), and in between came the older `f255b35ab584` from g1-m07 (19:32, 21:08) and g1-m15 (23:16). They differ only in four lines of `📕️norm/…/🗃️apps/` (en1997 and en1998), which the older text brings back. Every turn met the author's joined text there, five times since 17:54. The own lines were joined back four times; after the turn of 23:16:25 they were gone. Since 23:28 g1-m01, m07 and m15 hold `f2855a862a06`. Why g1-m07 and g1-m15 sent the older text again is not known.

Difference of the last secured own text (a0ea62e922e6) from live:
- own: `🀄️wfc`, `🀄️wfc/🧩️bitmap`, `…/🧩️grid2d`, `…/🧩️grid3d`, `…/🧩️shared`, `…/🧩️wfc2d`, `…/🧩️wfc3d` (each with its `📦️packages/🦀️rust`, except the first)
- own, taken out: `🀄️wfc/🧩️component/📦️packages/🦀️rust`
- NOT own: the four norm lines; they came with `f255b35ab584` and must not come back.

## Proposals (nothing done)
1. **g1-m20:** today's text of live; the one line `🀄️wfc/🧩️component/…` replaced by the seven own lines. Nothing else of the old text. The author decides, because live does not have these crates: the line alone on live would break the hub's workspace, so it belongs only on g1-m20, or to live together with the crates.
2. **g1-m21, three locks:** today's locks plus the dependency line in the block of `semio-renderer-wgpu-program-bridge`, and in the two services locks the block of `semio-renderer-wgpu-media-transfer` (version 0.1.0; needs `semio-framework` and `serde_json`). Simpler: Cargo adds both itself at the next run without `--locked`, since the manifest is there. Not tried.
3. **g1-m11:** nothing.

## Draft entries for the authors (not sent)
- g1-m20: "Your seven members below `🀄️wfc` are missing from `🌎️hub/Cargo.toml` since 31 December 23:16; your crates are untouched. Your last text is secured: a0ea62e922e6. Put back only those lines, not the four norm lines. / Deine sieben Mitglieder unter `🀄️wfc` fehlen seit dem 31. Dezember, 23:16 in `🌎️hub/Cargo.toml`; deine Crates sind unberührt. Dein letzter Text ist gesichert: a0ea62e922e6. Setze nur diese Zeilen wieder ein, nicht die vier norm-Zeilen."
- g1-m21: "Three of your lock files lost `semio-renderer-wgpu-media-transfer`. Your manifest still names it, so Cargo can add it again without `--locked`. Secured: 3f9cd9138e54, 9d9135c2abc8, f687a31874ca. / Drei deiner Lock-Dateien haben `semio-renderer-wgpu-media-transfer` verloren. Dein Manifest nennt es noch, Cargo kann es ohne `--locked` wieder eintragen. Gesichert: 3f9cd9138e54, 9d9135c2abc8, f687a31874ca."

## The 73 above 1 MiB
| File | Mac and number |
|---|---|
| `🌎️hub/Cargo.lock` (59) | g1-m22 25, g1-m02 24, g1-m18 4, g1-m06 2, g1-m11 2, g1-m20 2 |
| `✏️s/Cargo.lock` (7) | g1-m02 4, g1-m11 2, g1-m15 1 |
| `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock` (4) | g1-m02 3, g1-m18 1 |
| `📚️library/🔣️taxonomy.json` (3) | g1-m08 2, g1-m02 1 |

Package names cannot be had without the text: no verb gives a part of a file, and the larger reading waits for the user.

## Not asked
g1-m04, g1-m09, g1-m13 and g1-m19 answer nobody, so none of these landings could ask them, the latest being `backbone-of-m03-stage` (live since 02:46:24). `silent-macs-bell.py` rings when one reports again; then its unsent and its set-aside texts are listed and secured before anything else is done with it.
