# Connected narration for all five videos

The author approved one sample on 28 December 2026: `voice_flow_leistung.json` (new text) against `Beat1_Leistung` in the physics fundamentals clip (old text). Same voice, same style for all scenes. The author's words: the video should feel as if "some one is explain it well continuesly", and the voice must be "sync with every thing".

## What to change

Only the `NARRATION` texts (German and English) of each scene, the new class attribute `TOPIC_ENDS`, and small timing corrections where the picture and the sentence do not meet. Clause keys, their order and the drawing stay.

## How the text sounds

Read all scenes of a clip in order before writing. Then write the clip as one lecture.

1. **One person explains.** Whole spoken sentences; the speaker says "wir" and never addresses the viewer with "Sie" or "du", as in the sample. No telegram style, no "Titel: Aufzählung", no dash as a verb, no "Höhe = Leistung".
2. **Each clause leads to the next.** Take up what was just said or shown, then add one new thing. Vary the links; not every sentence may start with "Nun", "Also", "Jetzt", "Damit" or "Schauen wir".
3. **The first clause of a scene picks up the previous scene** in a few words. The last clause closes the thought. No "Im nächsten Video", no greetings, no praise, no filler.
4. **The sentence names what moves while it moves.** Look into the scene code: what appears during this clause, in which order? The sentence follows that order. Never talk about something that is not yet visible or already gone.
5. **Facts stay.** Same numbers, units, formulas, standards and statements as before. Add no fact, no number, no example. If an old statement looks wrong or two scenes contradict each other, keep it and list it for the author. Keep warnings and limits ("rund", "etwa", "im Beispiel").
6. **At most two subtitle lines, at most about 25 words or 9 seconds.** A short clause is fine if the picture is short.
7. **English says the same** in equally connected sentences. English is not spoken, but must fit two lines.

## How the voice reads

- Formulas and symbols stay in `$…$`; the lexicon speaks them. No spelled-out Greek letters or "Q-Punkt" outside `$…$` (the guard test rejects them).
- Units next to numbers are spoken in full ("0,7 kW" becomes "0,7 Kilowatt"). Write a single unit in words, because of the grammar: "eine Kilowattstunde", "mit einem Watt", not "1 kWh".
- Do not read a long formula aloud term by term when the sentence can say what it means; name one or two symbols at most.
- A sign without a spoken form stops the recording with an error; write it in words.
- Dashes are read as a comma. Prefer a full stop or a comma.

## Pace

Without speech a subtitle stays as long as it takes to read. With speech it stays as long as the recording plus 0.35 s. `TOPIC_ENDS = ("key", …)` on the scene class adds 0.5 s after a clause that closes a topic; use it one to four times per scene.

Check every scene with

    PYTHONPATH=$PWD .🧬semio/🎓️teaching/⚡️cache/python/bin/python "🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/🔊️speech/🎚️pacing/🐍️.py" "<clip>/🐍️.py" [Scene …]

It records changed clauses (about 4 s each; unchanged ones are reused), runs the scene without drawing (about 30 s per scene, so run a clip in the background and write the next one meanwhile) and prints start, speech, action and pause per clause. `action` is how long the picture moves in that clause.

- **`! long pause before`** (over 1.6 s): the previous clause's picture lasts longer than its sentence. First give that sentence something useful to say about what is moving. If there is nothing honest to add, shorten the slowest `run_time` of that clause (never below what is needed to follow it), or let the next caption begin while the motion ends.
- **`action` much shorter than `speech`:** something should keep moving or appear with the word that names it; split one reveal into the order of the sentence where the code allows it easily (`hold_for(..., during=…)`). Do not rebuild scenes.
- **`! speech longer than its subtitle` / `never shown`:** the clause key is not held; repair the call.
- **`caption_bar wrapped to 3 lines`** stops the run: shorten that clause.

Aim: spoken share 80 % or more per scene, no pause over 1.6 s, and no scene slower than it needs to be. Scenes without speech at the start (title, roadmap) may differ.

## Tests

Several tests hold old captions or durations. Change the expectation to the new text only where the test really checks wording; keep what it protects (a number, a term, an order). Run the clip's tests and the narration tests (`📝️narration/🧪️tests/🛡️guard`, `🪟️caption-layout`, `🧮️tex`) when a clip is done.

## Limits

One pacing run at a time, no video rendering, no pictures needed. No git command that changes the repository or the working tree. No further agents. No comments inside definitions; docstrings start with an emoji. Do not edit shared modules (visuals, fonts, speech, staffage); describe what is missing instead. The standing corrections in `FULL-PASS-BRIEF.md` stay in force.

## Log

`NARRATION-<video>.md` in this folder: per scene old and new spoken share, longest pause, picture timing changed (what and why), and open questions for the author.
