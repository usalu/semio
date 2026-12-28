# Raster proof handoff

The staging flow runs the drawing harness on the mounted candidate before the complete release gate. It checks startup, PNG import through the acceptance harness’s file-input seam, a settled Brush keyboard mark and pointer stroke, and exact undo and redo. The full release gate separately checks the rapid Eraser-to-Brush transition with both Enter and Space; a transition regression can fail the release while leaving the earlier ordinary-use proof available. Notices and provenance remain prerequisites for the early proof. After success it atomically moves the candidate into a unique `🗑️generated/poc-*/site` directory and records the early result beside the site. The complete release gate still precedes every sibling Pages checkout write. The proof survives later gate failure or cancellation.

Run only the early proof from the workspace root with:

```sh
SEMIO_LANGUAGE=en repo capacity run --memory=2048 --cpu=1 -- repo tools exec bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/stage-raster-pages.ts' '<vite-distribution>' '<pages-checkout>' --proof-only
```

The command validates the Pages checkout and uses the same pack, notices, provenance and mounted smoke as the full run. It retains and prints the proof path without running the complete browser suite or writing Pages. Full staging is a separate invocation with `--memory=3072` and without `--proof-only`; it repacks and reruns the smoke before the full suite and Pages write. Use the same Vite distribution while it remains present and unchanged. The producer’s writer lease ends before the staging command starts.

The retained path is printed by staging. For local preview, run `SEMIO_LANGUAGE=en repo tools exec --light bun -- <ticket>/site/serve.ts <printed-site-path> 0` and open the printed origin. Port `0` chooses an available port; omit the port for `8799`, or pass an explicit port. Stop the preview with Ctrl-C.

Validation: Bun transpiler parsed the changed staging, browser, and retention modules. The neutral JSON drawing contract covers settled Enter and both rapid Enter and Space paths; the retention fixture covers preservation on failure. The actual candidate browser smoke was deliberately not launched in this work.

The preview uses the same canonical host as release verification. A neutral HTTP fixture passed against the Bun HTTP client: root HTML, Wasm MIME and bytes, gzip and `gzip;q=0`, missing-path 404, nonzero dynamically assigned port, and signal-driven shutdown. The CLI was also started with port 0 and printed its assigned origin.

The mode contract and existing retention fixture passed (5 tests, 16 assertions); Bun also parsed the staging and mode modules. These lightweight checks did not run a real browser or stage Pages.
