# Mounted Results Pane Controls

On the stable preview with receipt `916549aa0f0f257af6c4a59851e5a895ee78e8b6be7a1c64dee92b9742e8f465`, both FEM dimensions passed `fem-results-playback-smoke.ts`: step in both directions, play/pause surviving panel reopen, and Once stopping at either endpoint. Both also passed `fem-result-display-smoke.ts`: successive Source, Mode and Contour edits preserve one another and survive closing/reopening Results. The latter tests the actual mounted controls and addressed config projection, not merely command construction. The script rechecks the receipt after each run.

No new host defect was established in these paths. The crowded mesh-window baseline is tracked separately by the integration lane. The first display probe used the wrong accessible label; it was corrected to the actual `Contour` label before the passing runs.
