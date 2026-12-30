# Optional browser probes for the Note release

The qualification watcher owns the exact release capture, descriptor freshness, managed browser gates and staging. Its port 6081 server closes when it exits. Use the managed checkout preview on port 6083 after staging. Verify the sealed artifact against the local files and HTTP responses first. Use the same 2048 MiB admission class as the release browser checks and run probes sequentially.

Set SEMIO_PROBE_URL to the verified loopback root and NOTE_CANDIDATE_ARTIFACT to the full release fingerprint for both optional release journeys. The runners check the fingerprint and release profile before browser launch and after completion. The viewer can still run source diagnostics when the fingerprint is omitted.

- Viewer journey [🧪️viewer-normal-journey.mjs](🧪️viewer-normal-journey.mjs) exports a Note archive and reopens it through the real viewer entry. It traces actions by instrumenting the renderer response in memory at two exact code anchors. It needs both unique anchors to establish trace coverage. It uses isolated browser storage and downloads. NOTE_VIEWER_CLOSE_EDITOR=1 exercises the closed-editor comparison.
- Offline media journey [🧪️offline-asset-candidate.mjs](🧪️offline-asset-candidate.mjs) permits service workers, creates a media widget from an authored silent WAV, waits for durable save and worker control, closes the editor, and opens an offline tab in the same context. It checks retained bytes, playback and seek. It does not test a browser process restart or delayed-load cancellation.
- Widget scroll fixture [🧪️widget-scroll-browser.mjs](🧪️widget-scroll-browser.mjs) runs current renderer source under Vite with a controlled projection. NOTE_PREVIEW_STYLES_DIR can select the verified candidate bundles for styles. The fixture still has no release guest. It currently exercises a single region of a Kanban widget.

Run each selected file from the workspace with `repo capacity run --memory=2048 -- repo tools exec --light node -- <ticket script>`.

Both candidate guards refused the installed prototype before browser launch in 20261228T085032411Z-94294-pym6k5 and 20261228T085032411Z-94295-ba0zb6. Nine guard cases, including exact positive identity from a controlled reader, passed in 20261228T085041958Z-95318-54le33. The exact release journeys remain pending.

The widget scroll fixture passed in Chromium in 20261228T083339609Z-76139-5y81dr with current source and installed prototype styles. Wheel scrolled the list 160 pixels and ArrowDown scrolled it 40 pixels. Neither input moved the camera or published a mutation. The fixture measures both after the separate focus reveal, which moved the camera four pixels.
