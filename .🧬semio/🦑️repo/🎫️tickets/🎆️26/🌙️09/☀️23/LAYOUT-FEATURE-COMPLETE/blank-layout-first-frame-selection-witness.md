# Blank Layout first-frame selection witness

Set `SEMIO_LAYOUT_BLANK_SELECTION_COVERAGE=1` for the [blank Chromium journey](/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/browser-react-journey.mjs:237). The normal journey and the existing Preview and export limits are unchanged when it is off.

The additional step runs after the Preview pixel comparison. It opens the Inspector and polls its visible `layout-play-inspector.patchFrame.x.input` and `layout-play-inspector.patchFrame.y.input` controls for the exact submitted values. It never clicks the frame row or canvas. The approved native Inspector exposes these controls only after resolving a selected frame from the interaction IDs. The strict blank baseline and exactly one minted frame then make the Inspector result a witness for automatically selecting that frame. The report records the frame ID, live control IDs, compared position and keyboard submission.

The repository Node syntax check passed in `20261227T075933916Z-6278-14h8vy`. Browser verification awaits the paired candidate.
