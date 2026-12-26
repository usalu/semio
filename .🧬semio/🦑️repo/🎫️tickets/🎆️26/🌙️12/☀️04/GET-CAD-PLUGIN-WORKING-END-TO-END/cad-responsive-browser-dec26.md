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

Substitute the new stage and its exact release ID to verify another candidate. The runner was syntax-checked only at this stage. Chrome was deliberately left unlaunched while the existing qualifications own their browser windows and capacity.
