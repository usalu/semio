# Trial findings (24 Dec, second site agent)

Build: `🗑️generated/site-trial-next` = 194f6609cf16 (channel 26 components of 22 Dec) + shell-next + 194f variant of the shell-release patches, `SITE_OUT=site-trial-next ./site-trial.sh`. Checked in headless Chromium (playwright, one at a time) at 1440x900 and 375x812, dark/light, en/de. Screenshots: `🗑️generated/shots/<page>-<desk|phone>-<dark|light>.png`. Horizontal overflow: 0 everywhere. No 404.

## Fixed (host patch in shell-release, or site module)
| fault | screenshot | fix |
|---|---|---|
| graph window blank without flow_core, reason only in console | generation2d-desk-light | 03: en/de notice with retry |
| extension failing after dispatch: nodes wait for ever, silent | generation3d-desk-dark | 03: waiting nodes marked failed, notice with retry/reload, evaluation cancelled |
| site header and note light while the editor is dark (the shell takes `.dark` from the document) | generation3d-desk-dark | site: editor frame has its own scheme |
| "Connect ports" button hidden under the window chips | generation2d-phone-light | 04 |
| "Empty canvas" English in German, off centre | generation2d-desk-light | 04 |
| `turn-settle` lacks `SurfaceRenderRefusedError` that `module-loader` imports (release copy does not bundle) | - | 05 |
| localhost hub fallback string fails the site check | - | 02 |

## Open
| fault | screenshot | who |
|---|---|---|
| flow browser engine absent from the trial ("Flow Wasm source is required"), so no graph is drawn | all editor shots | build agent: stage engines for f58975f9e9af |
| old components: `actor-poll.terminal`, `original-turn ... InvariantViolated`, `interactive-job.worker-continuation`; 3D preview keeps "Computing" and tool run "Running" because the plugin actor is dead | generation3d-desk-dark | re-check with channel 27 components |
| 3D values list shows raw JSON (`{'$schema': "number", ...}`) | generation3d-desk-light | generation3d component (Rust) |
| tool runs panel: "0Knoten und Netze" / "4nodes and meshes" without space; "Abschliessen" clipped | generation3d-desk-light | generation3d component / panel layout |
| 3D desktop: tool runs panel covers the preview window chips; "Computing" badge clipped by "Window Options" | generation3d-desk-dark | host layout |
| 3D: node problem list at bottom left runs under "Utilities" and under the failure notice | generation3d-desk-dark, -phone-dark | host layout |
| phone: title abbreviated "Proc 3D"; footer only "local only" | generation3d-phone-dark | accepted by the shell design |
| 2D has no `flow-extension-draw` in the trial | - | built for the release by the build agent |
| actions panel search field reads "[object Object]" (3D) | `acceptance-selftest/3d.9.desk-dark-en.png` | host (open) |
| a dead plugin actor shows the code "actor-poll.terminal" in place of the preview | - | host (open) |
