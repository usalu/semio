# Metadata Title browser control

The installed Chromium smoke recorded the authored Title input as `data-ui-node-key="pdf-page-title"` with `aria-label="Title"` and ID suffix `/pdf-page-title.row/pdf-page-title`. The capture does not establish visibility or commit behavior. An earlier role-only search waited on its first match and timed out. The current authored inspector declares commit on blur.

The shared test harness now uses the authored key and locale-matched accessible name for the Title input, opens the inspector tab if no matching input is visible, and fills and blurs that field. Readback prefers a visible match and can read a uniquely mounted field without moving focus while other inspector or history controls are active. The shared harness TypeScript parsed. The current-source acceptance run must verify the title in independent PDF reader output and after reopening. The installed smoke proved content editing and preserved metadata.
