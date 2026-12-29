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

## 29 December, 11:20: paused before a restart (disk full, swap 10 GB)

- **Physics:** no content change needed.
- **Cooling:** content corrected and tested. Render: solar Beat1, Beat5; sizing Beat3; summer strategy Beat2; transmission Beat1, Beat3; internal gains Beat2; heating comparison Beat1, Beat3 (Beat3 not viewed yet).
- **Heating:** content corrected and tested. Render: conduction Beat4_WattVergleich; convection Beat1_LueftungImWinter; internal gains Beat2_PersonenPhiP, Beat5_SummeUndDichte (not viewed); solar gains Beat2_BestrahlungUndFlaeche, Beat8_Hauptgleichung; calculation AnlagenVerluste (label not viewed after its last change).
- **Energy Balance:** content corrected, recorded and tested, details in FINAL-FIXES-demand.md. Open: look at certificate Beat3 (32 to 46 s), chapter pictures 02 to 07 and regulations Beat1. Render: recap Beat2, 3, 4; regulations Beat1, 2, 3, 4; demand-power Beat3; AnlagenVerluste; system-losses Beat3, 4; primary-energy Beat1, 2, 3, 4; certificate Beat1, 2, 3; practice Beat2, 3. Two shared segment-count tests fail (135 instead of 138), cause not yet known.
- **Ventilation:** not started, agent a12d7bef83747b41f: No. 1 (mechanical Beat4 `intro`, docstring, region), No. 13, handoff wording.
- **Outside the clips, open:** quizzes say "Kühlbedarf", "GEG § 85", "GModG (vormals GEG)" in an English text; Physics energy-conservation label "≈ 100 W" at a desk.
- **Render order:** Ventilation, Heating, Cooling, Energy Balance. One at a time, at least 5 GB free at the start.
- Full pacing lists for the check are in 🗑️generated: Physics pp_new, Ventilation pv_final, Heating ph_final, Cooling pc_final2, Energy Balance pd_final.
- User's commit 9b326787499 (🚩️004) contains the state of 10:10, before most content corrections. Commit text for the corrections (🚩️005) is promised.

## 29 December, 18:05: content corrections finished

This section replaces the open points of the 11:20 section.

| Video | In `rendered/` since | Length |
|---|---|---|
| Physics | 17:39 | 15:11 |
| Ventilation | 16:33 | 26:21 |
| Heating | 17:42 | 27:50 |
| Cooling | 16:41 | 15:30 |
| Energy Balance | 18:00 | 41:19 |

- All changed scenes are corrected, recorded, rendered and confirmed in the finished videos (`FINAL-REVIEW.md`). H34 (Heating, 21:41, 0.3 s) stays on purpose.
- The segment-count tests were stale and are corrected (135).
- Known failing tests: `staffage_only` (24), `course_staffage` (1, unused casts), `references` designation scan (1).
- Outdated energy videos on this Mac are deleted at the author's request.
- The timing lists in the generated folder are deleted; `pace.sh` writes them again.
- Not checked: the sound of the voice, English, the original DIN and VDI texts.
- Open for the author: monthly bars (about 13,900 kWh) against the annual bar (11,500 kWh); quizzes: Physics "GEG § 85", Cooling "Kühlbedarf".
- The corrections are not committed. The last commit is 9b326787499 (🚩️004).
