# Desktop Examples catalog journey

The declared picker fixture gives Demo no streams and Synthetic Orbit one image stream of 36 frames. The media panel renders image sequences as a photo count; the new optional `shell-canonical-examples-catalog` journey selects Orbit and then Demo through the desktop combobox, witnesses focus and increasing committed selection sequence, waits for the opening notice to clear, checks for refusal, and checks the actual media panel for 36 photos followed by removal of the Orbit stream. It does not start reconstruction. The existing Demo Session/No example cross-browser journey remains independent. The catalog step is excluded from an unfiltered default run and must be requested explicitly.

Both modified modules passed `repo tools exec --light node -- --check` after their final edits. No browser was started. Run against the chosen served packed candidate with a governed browser reservation:

```sh
PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright" \
repo capacity run --memory=1536 --cpu=2 -- repo tools exec bun -- \
  './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🧪️remodel-live-journey/📜️journey.mjs' \
  --packed --browser chromium --steps shell-canonical-examples-catalog --url 'http://127.0.0.1:PORT/' \
  --out './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/canonical-catalog'
```

The first governed Chromium run against the historical packed candidate committed Synthetic Orbit and visibly rendered `36 photos · 320 × 240 Synthetic Orbit`; no opening refusal or console error appeared. The journey failed because its presumed stream DOM id was not visible, before attempting Demo. The selector now uses the existing `holds`/`photoCount` witness for the visible 36-photo count. For Demo, the declared picker fixture has no streams; the Media renderer chooses `No photos or video imported yet` precisely when its stream collection is empty, so the journey requires that visible status and a zero photo count. A refused example or failure to leave its opening UI remains a failure. The revised browser journey has not yet been rerun.
