# Grid2D browser proof of concept

This is a standalone, bounded Grid2D demonstration, not the production application. Its minimum-remaining-values selection and arc revision follow the reference engine's `⚙️engine/🧭️heuristics/🦀️.rs` and `⚙️engine/🔁️prop-ac3/🦀️.rs`. It uses its own seeded random generator and copied-domain backtracking, so identical output to the production engine is not claimed. The model describes directional edge matches; it does not support production artifact formats, weighted entropy, masks, or global constraints.

Open `🗑️generated/grid2d-poc.html` in a browser. Select a language and a tile, then click a cell to pin it. Click again to clear the pin. Solve updates the live preview in bounded chunks; cancel stops work. The seed reproduces the same result for the same inputs.

From the ticket folder, run `repo tools exec --light node -- browser-poc/test.js` to validate the solver against language-neutral cases, `repo tools exec --light python -- browser-poc/sqlite-oracle.py` to independently enumerate their solutions with SQLite, and `repo tools exec --light node -- browser-poc/build.js` to build the standalone HTML. Run `repo tools exec --light node -- browser-poc/browser-test.js` for the Chromium interaction checks.
