# Status, 29 December 2026, 02:30

The author approved the voice (Thorsten, offline) and the connected text style on the physics sample and wants both in all five videos, "carefull the voice be sync with every thing".

| Video | Pictures | Connected text and voice | Final render with voice |
|---|---|---|---|
| Ventilation | done | done | **in `rendered/`** (29 Dec 01:45, 26:21) |
| Physics | done | done | **in `rendered/`** (29 Dec 01:18, 15:10) |
| Heating | done | done | **in `rendered/`** (29 Dec 01:58, 27:45) |
| Energy Balance | done | done | **in `rendered/`** (29 Dec 02:13, 40:24) |
| Cooling | done | done | **in `rendered/`** (29 Dec 02:19, 15:17) |

- All five videos have the voice and were reviewed: 117 findings, 10 must fix, `FINAL-REVIEW.md`. Fixes: Ventilation, Physics and Cooling first (`FINAL-FIXES-ventilation.md`, `FINAL-FIXES-physics-cooling.md`), then Heating and Energy Balance. Physics fundamentals must be final before Heating or Cooling is rendered. Afterwards render the changed scenes again, check, copy to `rendered/`.
- 18:32: macOS itself empties `~/Library/Caches` when the disk is nearly full (`cache_delete`), and with it `libcairo` and the pinned bun. `finals.sh` now restores them and tries again; it renders two scenes at a time.
- The outdated Cooling and Energy Balance videos were deleted at the author's request.
- **Finished on 29 Dec 02:30.** All review findings that were to be fixed are fixed, rendered and checked in the finished videos (`FINAL-REVIEW.md`, "Second look" and "Last check"). Open: the author's answers (`QUESTIONS-FOR-AUTHOR.md`). Not checked: the sound of the voice, English, the Cooling label at 05:26 (calculated, not looked at).
- Tools: `pace.sh <clip folders>` (timing), `final_check.sh <video> <N> <timing file>` (render and check), `publish.sh <video> <N> <file name>` (copy to `rendered/`), `flash.py <video file>` (short flashes). They write to `$TMPDIR/semio-final`.
- Dependencies between videos: Cooling solar-radiation and system-sizing import the Heating solar-gains clip; Energy Balance uses `AnlagenVerluste` from Heating calculation; Heating and Cooling use `Beat6_ThermischeMasse` from Physics. Also a new `timing.json` (written by every pacing run) counts as a change.
- The last scene of a chapter must not end on an empty picture, or declare a `poster` in `🎬️clip/🔣️.json` (done for Physics).
- Heating shares `Beat6_ThermischeMasse` with Physics and Cooling: never render a video while the fundamentals clip of Physics is being edited.
- Every clip must call `load_vo_timing(_VO_TIMING)`, otherwise the render ignores the voice lengths. Six Heating clips did not; fixed. The pacing check now loads the timing as the renderer does and a test covers all clips.
- After each final render compare the scene lengths with the pacing report and list silences over 1.6 s before copying.
- Rules for the text: `NARRATION-BRIEF.md`. Timing check: `🔊️speech/🎚️pacing/🐍️.py`. The voice lives in `⚡️cache/voice` (git-ignored).
- Final render: `finals.sh <video …>`; its exit code 1 at the last step (interface chrome) is expected. The complete video is `videos/final/de/speaker/<N>/content.mp4`, copied to `rendered/`.
- `finals.sh` stops below 1500 MB of free disk space. Not more than two agents at once on this Mac (16 GB memory).
- After the renders: one bounded review of the finished videos, for ventilation and heating the first one.
- "Knapp eineinhalb Teelichter" is decided. The old render pieces of 8 to 14 December in `videos/final/de/speaker/s` may only be deleted if the author agrees.
- The launcher is in `~/.local/share/semio/launcher/bin`, not on PATH; add it before any render. If `libcairo` is missing, the machine cache was cleared: `bun 🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python/🧱️native/🟦️.ts` restores it.
- 15:45: shared overview scene: bracket drawn while its sentence is spoken, card size per video, pictures 0.82 high; Physics uses the tall cards (nobody has looked at it yet).
- Then: one bounded review per finished video; clean up unused staffage casts and `staffage_only`.
