# Narration of the ventilation video

One connected lecture in German and English, following `NARRATION-BRIEF.md`. The shares are measured with the offline German voice, not on rendered video. "Longest pause" is the longest silence between two sentences of the narration.

| Scene | spoken old | spoken new | longest pause old | longest pause new |
|---|---|---|---|---|
| Roadmap | 80 % | 86 % | 1.7 s | 1.7 s |
| Need 1, demand | 77 % | 88 % | 2.7 s | 1.5 s |
| Need 2, routes | 88 % | 88 % | 0.8 s | 1.2 s |
| Volume 1, inner volume | not recordable ("DIN/TS") | 89 % | – | 1.3 s |
| Volume 2, air change | 86 % | 89 % | 2.7 s | 1.2 s |
| Volume 3, volume flow | 82 % | 91 % | 6.6 s at the start | 1.2 s |
| Heat flow 1, heat of the air | 91 % | 89 % | 1.1 s | 1.3 s |
| Heat flow 2, sensible heat | 92 % | 90 % | 0.9 s | 1.4 s |
| Heat flow 3, latent load | not recordable ("/") | 89 % | – | 1.2 s |
| Heat flow 4, winter and summer | 89 % | 88 % | 1.0 s | 1.5 s |
| Natural 1, window rules | 87 % | 88 % | 1.7 s | 1.2 s |
| Natural 2, burst or tilt | 91 % | 90 % | 0.7 s | 1.2 s |
| Natural 3, cross ventilation | 83 % | 85 % | 3.1 s | 1.4 s |
| Natural 4, buoyancy | 92 % | 90 % | 1.1 s | 1.5 s |
| Natural 5, night | 88 % | 88 % | 0.7 s | 1.2 s |
| Natural 6, limits | 89 % | 89 % | 0.7 s | 1.2 s |
| Mechanical 1, basic types | not recordable ("Zu-/Abluft") | 87 % | – | 1.2 s |
| Mechanical 2, heat recovery | not recordable (minus sign) | 89 % | – | 1.5 s |
| Mechanical 3, comparison | not measured | 89 % | – | 1.2 s |
| Mechanical 4, duct | not measured | 89 % | – | 1.5 s |
| Handoff 1, summary | 91 % | 91 % | 0.7 s | 1.2 s |
| Handoff 2, handover | 90 % | 89 % | 1.1 s | 1.2 s |

## Picture timing changed

- Need 1: breath runs 1.6 s before the 420 ppm reading is marked, the falling values take 5.4 s instead of 4.0 s, so that they fall while the sentence says so.
- Need 2: the temperature difference appears 3.4 s (winter) and is ringed 2.0 s (summer) into the clause, when it is named.
- Volume 1: the dimensions appear when they are spoken (1.4 s later), the section fills in 3.4 s instead of 2.0 s, the pull into the depth starts at "Ziehen wir ihn", the walls turn yellow 1.6 s later.
- Volume 3: the voice starts with the caption (was 6.6 s late), the 440 axis starts at "440 Kubikmeter", the hour bar fills at "über eine ganze Stunde".
- Volume 1, 3: walls turn yellow and the hour bar fills when they are named.
- Heat flow 1: the 5 °C cube appears at "Kältere Luft ist dichter", the value in Wh at "Wattstunden", the SI card at "in SI-Einheiten".
- Heat flow 2: the indoor temperature, the volume flow and c_Luft count up when they are spoken; the change to summer is split into the season (1.2 s) and the values (3.8 s), the transition document has the same durations.
- Heat flow 3: outdoor and room air humidity rise one after the other, each with its sentence; water, heat of vaporisation and volume flow count up at the spoken number.
- Heat flow 4: the arrow to cooling comes at "die Kühltechnik".
- Natural 1: the window opens at "öffnen wir weit", closes at "drosseln wir", and the three rings follow people, temperature, duration.
- Natural 2: thermostat, wide window and tilted window move one after the other; the valve opens at "das Ventil öffnet"; the factor of the comparison comes after both totals; in summer the wide window opens at "öffnen wir weit".
- Natural 3: the outlet narrows at "Verengen wir" and opens at "öffnen wir ihn"; both sides close at "schließen beide Seiten".
- Natural 4: both densities, their difference, 0.8 Pa, 1.15 m/s and 250 m³/h appear with their number.
- Natural 5: blind, remaining rays, red curve, night opening and closing in the morning follow the sentence.
- Natural 6: 1500 W appears when it is spoken.
- Mechanical 2: supply air reaches 16 °C at "Die Zuluft steigt so", the rings of the formula, the shrinking bars, 5 K, the latent winter bar and the two results follow the sentence.
- Mechanical 3: the bar of the central system grows at "Damit sinkt der Verlust"; the decentral bar grows in the supply half of the cycle; 10 % appears at "bei η gleich 0,9".
- Mechanical 4: the rings on q, v and A, "viel zu schnell", the final area, the larger cooling duct and the two handover chips come one after the other with their words.
- Handoff 2: sensible and latent bars grow one after the other with their numbers; the sum, the design airflow and the storage mass appear when they are named.

## Open

- Roadmap: 1.7 s of silence before the handover. The shared roadmap module draws the last bracket without speech; the clip cannot change that.
- The author should decide: mechanical 4 calls 0,061 m³/s (220 m³/h) the "Hygieneluftstrom", while volume 3 gives the hygiene demand as 120 m³/h for four people. Both statements were kept.
- "Sensibel" and "fühlbar" are both used; mechanical 2 now says once that they mean the same.
- DIN/TS 18599-1, DIN EN 12831-1 and DIN 1946-4 are written "DIN TS 18599 Teil 1", "Teil 1" and "Teil 4", because the voice cannot say the slash and reads "18599-1" as "18599 bis 1".
- Wishes for the shared lexicon: speak the indices "Luft" and "eff" as words (the captions therefore use upright text for them), inflect units after a dative, and speak ρ(θ) without "Klammer auf".
- Long factor chains such as 1,2 kg · 1005 J/(kg K) · 1 K are shown but not read out.
- Changes after the final review (texts of Heat flow 2 and Handoff 1, timing of several scenes) are listed in FINAL-FIXES-ventilation.md.

## Checks in the final state

- Ventilation tests: transitions 7/7, numbers 5/5, architecture 30/30, volume 2/2, mechanical 1/1. The durations of three transitions in the heat-flow document were changed together with the scene; no expectation in a test was changed.
- Narration tests for ventilation: guard 3/3, caption-layout 8/8, tex 9 run, 1 skipped. `tex` needs the Python module `jsonschema`, which is missing in the teaching environment of this Mac; it ran with a temporary copy.
- `LAYOUT_CHECK=1` at the end of every movement, without video, in German: volume 1, 1 and 6 findings, the same numbers as after the picture pass; 0 in all other scenes. Findings "caption has N lines" are a counting error of the checker for captions with formulas. The roadmap was not run.
- Voice against picture: the start of every spoken phrase was compared with the start of every animation, for all scenes except the roadmap.

## Not checked

- Nobody listened to the recordings; pronunciation was only read as text.
- No pictures or video were looked at after the timing changes, neither in German nor in English. Overlaps in the middle of a movement were not sampled again.
- English: only the two-line limit was checked, not the timing; there is no English voice.
