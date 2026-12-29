# Narration of the physics video

One connected lecture in German and English, following `NARRATION-BRIEF.md`. The shares are measured with the offline German voice on the recorded clauses, not on a rendered video with sound. "Longest pause" is the longest silence between two sentences.

| Scene | spoken old | spoken new | longest pause old | longest pause new |
|---|---|---|---|---|
| Roadmap | not measured | 84 % | – | 0.7 s |
| 1 Power | 87 % | 89 % | 3.3 s | 1.2 s |
| 2 Energy in everyday life | 86 % | 89 % | 4.7 s | 1.5 s |
| 3 Conservation | 65 % | 87 % | 13.6 s | 1.5 s |
| 4 Heat pump | 89 % | 90 % | 1.4 s | 1.5 s |
| 5 Radiation | 87 % | 88 % | 1.5 s | 1.2 s |
| 6 Thermal mass | 71 % | 88 % | 4.0 s | 1.6 s |
| 7 Sensible and latent | 71 % | 90 % | 6.7 s | 1.2 s |
| 8 Summary | 87 % | 87 % | 0.7 s | 1.2 s |

## Text

- Scene 1 has the approved German text word for word, with matching English and the topic ends `formula`, `joule`, `prefix`, `scale4`. The subtitle of `scale4` has a fixed line break before "auf rund 9 TW", because the automatic wrap parted "9" and "TW". Words and sound stay the same.
- P21: the zeros part of scene 2 (`zeros`, `prefix`) is shorter and points back to scene 1 ("wieder die Nullen", "bleiben gleich"). All numbers and names stay.
- Scene 4, `compare2`: "electricity can cause exhaust gas elsewhere" moved completely into the next clause (`power`), which says it in full.
- No slash and no minus sign in the prose; standards are written "DIN EN 14825", "VDI 4650 Blatt 1".

## Picture timing changed

The clip has a small helper `_until(scene, second)`: it keeps the picture until this second of the running sentence, so that the next value appears with its word. `_reveal_zeros` and `_reveal_prefixes` take one spoken second per row.

- Scene 1: every value, bar and row of the ladder follows its number.
- Scene 2: speech bubble at "Dann heißt es"; the level, formula and area of 1 kW over 1 h come one after the other; the vacuum cleaner starts at "läuft"; the results 3 520 kJ, 3 600 kJ and about 1 kWh appear when they are spoken, the equals sign waits for them; rows of zeros and names one by one; tealight, vacuum cleaner, household, house, Germany and world each with their name; glass, ceiling and openings with their word.
- Scene 3: the law runs in 8 s instead of 21 s; 80 J, 50 J, 30 J, 20 J and 10 J come one by one; the lamp values at "60 W" and "5 %".
- Scene 4: final energy, ambient heat and useful heat one by one; COP at "Leistungszahl"; the bars of wood, oil, gas, heating rod and heat pumps grow singly with their numbers.
- Scene 5: g-value, short and long wave, solid glass and low-e coating, both room temperatures with their words. In summer the room first heats up to 35 °C, then the blind comes down.
- Scene 6: volume, mass, 480 kJ and 0,13 kWh with their numbers; "frei von Verkleidung" and the air flows follow the sentence; a still of 2.5 s and slow fades are gone.
- Scene 7: the water heats up while the sentence runs and reaches 419 kJ when it is spoken; 2 257 kJ and the factor 5.4 follow; 4 g, 15 g, 27 g one by one; 20 °C, 50 % and 7 g one by one; the air reaches the dew point at "9 °C"; droplets, running down and condensate follow the sentence; 70 W, 30 W and 45 g/h count up singly.
- Scene 8: the first row waits until "Leistung" is spoken.
- Two transitions in the document (`law.sum-to-heat`, `law.heat-to-room`) have the same new duration of 1.8 s as the scene. The direct `ReplacementTransform` of the tank label is replaced by a movement of the label.

## Roadmap with the taller cards

Looked at in a preview: it reads well, nothing overlaps, arrows and subtitle are clear of the cards. Two remarks: the heat pump pictogram stands very close under its label "Wärmepumpe" and looks more like a door or window than a heat pump; the pictures of cards 1, 2 and 5 are limited by their width and so stay small in spite of the taller card.

## Open

Questions for the author, statements left as they are:

- P12: triple glazing "about half" against double glazing with g = 0.60.

Wishes for shared modules (not changed):

- the speech lexicon does not know the unit `TW`;
- the automatic subtitle wrap parts a number from its unit ("9 | TW", "95 | %") and even digit groups ("4 | 000"); this clip avoids it by wording and one fixed line break;
- `_until` stands in every clip, it belongs into the shared narration module;
- `LAYOUT_CHECK` counts the parts of a formula subtitle as own lines ("caption has N lines"), a false alarm.

## Checks in the final state

- Pacing of all eight scenes and the roadmap: no sentence cut off, no pause over 1.6 s.
- Clip tests 17 of 17, roadmap tests, narration guard, subtitle layout and spoken formulas pass. The transition guard only still names two direct `Transform` calls in the ventilation clip `architecture` (lines 477 and 484), which is outside this task.
- Previews of all scenes looked at as contact sheets (one frame per 1.5 to 2 s): nothing overlaps, picture and sentence agree. Beat 1 was looked at before the last change to `scale4`, which only moves its line break.

## Not checked

- Nobody listened to the recordings; sync is measured from the recordings, not heard.
- The English version: text and two-line fit are checked, its timing is not.
- The full-quality render.

## After the final review

- Scene 2, `chapters`: names the chapters that really follow and points to the ventilation and heating videos.
- Scene 8, `next`: "Mit diesen Bausteinen" instead of "diese sieben Bausteine", because the roadmap counts six.
