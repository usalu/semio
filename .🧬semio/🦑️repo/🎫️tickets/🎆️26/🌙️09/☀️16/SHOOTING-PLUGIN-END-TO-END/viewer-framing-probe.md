# Viewer framing probe

Journey 11's 2026-12-29 run started at 13:08 UTC and captured `11-viewer.png` at 13:15:36 UTC. Its reported threshold result was `{span:0.9875,x:0.49375,y:0.12916666666666668}` while the full screenshot shows the model centered with visible margins. The previous probe measured all dark pixels in a page screenshot, hiding only the shot frame, and cached the canvas rectangle before retries. It could therefore count overlapping chrome or use a stale rectangle; the screenshot does not establish which of those occurred.

The probe now takes a fresh actual scene-canvas element screenshot on each retry while temporarily hiding other page elements, crops the middle 80% with Sharp, and retains the original span, center and edge-margin criteria. The separate full viewer screenshot is still captured without isolation. Node syntax check passed (`20261229T131722426Z-98755-eube4i`); the revised probe has not yet been run in a browser.
