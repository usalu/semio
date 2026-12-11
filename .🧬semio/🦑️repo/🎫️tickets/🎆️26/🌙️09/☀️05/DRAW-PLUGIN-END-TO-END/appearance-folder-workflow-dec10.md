# Appearance Folder Persistence Workflow

The ticket-local `appearance-folder.mjs` creates one rectangle in a blank drawing, gives it the fixture name, attaches a fresh folder and waits for its initial event log. It changes the Inspector solid fill to `#112233`, requires a subsequent event-log increase and Saved status, then checks the exact field and painted pixels. It reloads, activates `s-folder-reconnect`, reselects the sole named rectangle, checks the exact same value and an independently Sharp-decoded canvas screenshot, and requires no captured guest, typed-operation or surface faults.

The fixture `appearance-folder.json` has a strict language-neutral schema. The separate `appearance-pixels.test.mjs` independently creates a small PNG and verifies that the Sharp matcher distinguishes the opaque target, another color and transparency; it passed 1 test / 3 assertions. Node syntax check and strict fixture validation passed. These checks do not execute the mounted workflow. No browser or build was started.

Once the fresh served artifact is available, run with explicit component and semantic receipt hashes:

```sh
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/appearance-folder.mjs' --serve http://127.0.0.1:6064/ --locale en --output '<fresh-ticket-generated-directory>' --component-sha '<sha256>' --semantic-sha '<sha256>'
```

The runner compares the served receipt before and after the workflow and records it in the report. That receipt comparison alone does not independently hash served core modules or prove source correspondence; run under the existing pinned head and served-core attestation for that stronger claim. Output directory and nested document folder must be fresh. The runner enforces the 256-character path constraint. Actual selectors, timing and persistence still require the first live run and must not be reported as passed until that run.
