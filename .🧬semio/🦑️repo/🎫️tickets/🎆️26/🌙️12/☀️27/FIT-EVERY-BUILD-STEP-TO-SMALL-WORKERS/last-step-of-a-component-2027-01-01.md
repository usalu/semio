# Why the last step of a component books about 4,000 MB (1 January 2027, 03:40)

Read from the jobs' outputs, the profile policy and the finished crates in the hub's cache. Nothing was compiled for this. The measurement on a Mac is still to come.

## What it is

There are two different steps, and they have different causes.

| Booked | Crate | Step |
|---|---|---|
| 3,834 MB (stdio-media) | `semio_hub_stdio_media`, a library | code generation of the last library crate |
| 3,996 MB (mathematical) | `semio_hub_mathematical_component` | the component crate: joining all crates to one file. 3,996 was a guess of the Mac; measured at 03:05 on g1-m10: 4,676 MB (remote-exec) |

- **Joining the whole program (LTO) is off.** The release profile of components is opt-level s, 16 codegen units, no debug data, LTO off (`🎚️mode/🦀️profile/🧬️schema/🔣️.json`, `component-lean`). So the variants "LTO thin" and "LTO off" fall away.
- The booking is the highest learned peak plus 15 %: 3,355 MB would give 3,858.
- The front end already falls back to one thread when a crate's known peak is above 1,536 MB (`🧵️threads`). Whether it did so in these runs is not recorded in the outputs.

## Highest peaks in play's outputs (MB, wasm32-wasip2, release)

Component crates: mathematical 4,676, stdio-binary 4,187. For the others no figure is printed.

| Library crate | Peak | Apps in it |
|---|---|---|
| stdio-bim | 4,108 | 14 |
| stdio-video | 3,538 | 4 |
| stdio-media | 3,355 | 4 |
| stdio-binary | 3,252 | 10 |
| docx, pptx | 3,136, 3,086 | 6 each |
| tiff, svg, gif, jpg | 2,760, 2,751, 2,591, 2,476 | 4, 6, 4, 4 |
| png, bmp, idml | 2,009, 1,952, 1,925 | 2 each |
| json, xml, html (one app each) | 1,643 to 1,879 | 1 |

media, video, binary and bim are the components whose apps are ALL compiled in one crate. The other Stdio components with this peak known have a crate per format (`appLibraries` in `🧩️composition/🔣️.json`). The peaks fall with the number of apps, down to about 1,650 to 1,900 MB for a single one.

## What can be done

1. **Only the way there: a crate per format for media, video, binary and bim.** Stage `stdio-apps-have-a-crate-per-format-stage`, sum b0bc9e4b…, 72 files, written by the repo's own generator (`lay-split-apps-stage.py`). Expected from the table: 1,950 to 2,750 MB instead of 3,250 to 4,100. Not compiled. The behaviour should stay, the bytes of the file will not be the same.
2. **The same code twice:** `semio_plugin_actor_input_decoder` and `semio_plugin_actor_input_wire` hold 16.8 MB of functions with the same names, in all components. Cause: both make the typed receiver for `ActorInput`, and neither depends on the other. My older stage `actor-input-is-decoded-once-stage` cures it. Its six source files still fit live, 44 of its 182 lock files have moved and must be laid anew. How much of it reaches the finished file is being counted.
3. **The joining step** is open. It needs the memory per phase from the measurement.

## The measurement (asked of remote-exec at 03:05; the variants with other profile settings are refused by the profile check and are dropped)

One Mac, stdio-media, only the last crates differ: as now with memory per phase; 64 codegen units; 1 codegen unit; one code thread; the split of point 1.

## Limits

Peaks come from different Macs and loads. The table names only crates whose peak was printed (above 1,536 MB for libraries). "Same names" means the same function for the same types; the bytes were not compared.

## From play's night (play-on-the-fleet, about 06:00), for the order of work by day
Its list `what-slowed-play-2027-01-01.md` lies in the shared notes. Its figures, not measured by me:
- The last two crates of a component: 68 minutes in 20 green builds. Per build, both new: stdio-bim 10.6 minutes, stdio-binary 7.9, stdio-documents and stdio-text 5.2, stdio-media and stdio-video 4.5, stdio-pdf-1-4 3.0.
- So bim and binary come first. Both are in `stdio-apps-have-a-crate-per-format-stage`.
- The describing tool: about 3 minutes per job, some 430 crates restored for one finished program.
- To measure stdio-media: `cargo carried --platform=darwin-arm64 --source=b86da729efc2373d789297fc193880c86c1c15ec7547ed933b5c7a60971900be --action=build --configuration=release --target=wasm32-wasip2 --lib --packages=semio-hub-stdio-media-component --output=<folder> 🌎️hub`, best on g1-m22; the source folder `~/.local/share/semio/play-whole-folder` is frozen. `stretches.py <job output>…` in play's ticket folder cuts a build into its parts.
