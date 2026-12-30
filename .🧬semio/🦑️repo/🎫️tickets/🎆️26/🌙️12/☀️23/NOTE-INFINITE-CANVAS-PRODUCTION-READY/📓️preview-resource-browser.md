# Source-backed media resource lifetime

Managed light run 20261228T081551207Z-75737-lpe673 passed in headless Chromium using the current source InkAssetPreview through a ticket-only Vite/React harness. The fixture synthesizes silent 8 kHz mono 16-bit PCM WAVs of four and five seconds; no external media or music is used. A Playwright user click was trusted and invoked actual native audio playback, with the audio element focused.

A rerender with a new asset object but the same key and bytes retained the same focused element while it remained playing and its playback time advanced. Replacing the source under the same key detached and paused the old element. A second trusted play click started the new five-second audio; changing the asset key while retaining those exact bytes again detached and paused that playing element. Explicit synthetic error events on the two detached old elements did not hide the current player. There were no page errors.

The stale-error events were manually dispatched and do not establish that Chromium naturally emits such an event after source replacement. This proof covers the audio source component and native headless Chromium playback, not video, other browsers, the full Note guest, or the release artifact. The distinct harness is 🧪️resource-lifetime-browser.mjs with its companion HTML/TSX; no production source changed during this proof.
