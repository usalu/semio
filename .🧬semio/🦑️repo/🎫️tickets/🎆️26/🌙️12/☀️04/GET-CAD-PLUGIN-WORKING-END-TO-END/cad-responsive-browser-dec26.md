# CAD desktop and mobile browser smoke

Existing packaged CAD browser checks cover desktop tools, downloads, recovery, and search. The material and numeric runners use a fixed desktop mouse context. The ticket also has responsive UI component tests and native layout notes. No existing ticket runner was found that opens the packaged editor in a narrow touch-enabled Chrome context and verifies the actual window controls and viewport input. The new [browser runner](cad-responsive-browser-dec26.mjs) fills that coverage gap without changing CAD or the Pages checkout.

The runner serves a specified final stage read-only, verifies its release ID against the root HTML, and records the index SHA-256. It opens the CAD editor route in separate 1,400 × 900 desktop mouse and 390 × 844 phone portrait touch contexts, sequentially in one browser process. Each case checks the visible width, whether Chrome exposes touch, and a real CAD viewport with unique document object IDs. If the single visible mobile viewport belongs to a different pane, it activates the accessible **Shape** tab.

Both cases open and close the accessible **Utilities** button, check its expanded state, then use **Search** to choose the exact **Line** result. The test computes each browser action point from the actual control or viewport bounds and verifies the foremost hit with `elementFromPoint`. It requires a trusted pointer event with the matching `mouse` or `touch` type. The actual drawing must advance from the start-point to the end-point prompt while the sorted document object IDs stay unchanged. It reports per-case touch and pointer evidence, control and viewport dimensions, prompts, and any browser or guest fault. The check covers Chromium touch emulation and responsive layout, with browser and operating-system UI outside the case.

Each context has a 125-second limit. Both cases share the existing static host, one ephemeral loopback port and one browser process. The script closes the browser and server on exit. On this Mac it uses the registered Chrome channel. `CAD_BROWSER_CHANNEL` can select an installed browser channel in other environments.

When the existing browser checks finish and capacity is available, the example retained-release invocation is:

```sh
SEMIO_LANGUAGE=en repo capacity run --memory=2200 --cpu=2 -- \
  repo tools exec --light bun -- "<ticket>/cad-responsive-browser-dec26.mjs" \
  "$HOME/.sbc/site-v192r" 3c5f0a81d422
```

Substitute the new stage and its exact release ID to verify another candidate. Append `--desktop-only` to run a single desktop context.

## Exact renderer release `0c8fd3e76379`

The qualification stage is `~/.sbc/r3dec26-qual`, with index SHA-256 `e5e5dc1f5ed01461c1df3851040dd4dbfbe7bafef4f970bf111f0f8580912d58`. The phone case passed in run `20261226T180328999Z-53989-s1q0ef`. Chrome exposed a 390 px visual viewport and one touch contact. It displayed 15 CAD objects, tapped the **Utilities** and **Search** buttons and the exact **Line** result, and delivered a trusted touch hit to the Shape drawing surface at `(203, 535)`. The tool advanced from the start-point prompt to the end-point prompt. The case asserted all object IDs stayed unchanged. The two pane buttons were each 44 CSS px high.

The desktop case in that run displayed the expected 1,400 px viewport and 15 objects. It timed out before making a pointer gesture, while fetching `aria-expanded` from the exact accessibility-name locator for **Utilities**. The frozen renderer source renders a nested drag grip in desktop pane toggles and omits that grip on mobile. That makes an exact name equality check brittle. The corrected harness uses the pane slot and unique button markup to find the control, records its actual accessibility snapshot, and still requires the expected accessible label and trusted pointer input. Its dynamic hit finder excludes the nested drag handle. A separate exact-release desktop Diameter click witness already passed in `20261226T180218036Z-51129-1cx76n`.

The targeted desktop-only case passed under a 2,000 MB reservation as `20261226T180606248Z-61409-g089n2`. Chrome exposed the computed names **Utilities Click and hold left click to drag Utilities** and **Search Click and hold left click to drag Search**. These names explain the failed exact-text locator. Trusted mouse clicks reached both named 24 px high controls, the **Line** result, and the Shape drawing surface at `(364, 287)`. The prompt advanced from the start point to the end point and all 15 object IDs stayed unchanged. The desktop and phone cases therefore passed on matching release and index bytes across the two runs.
