# Procedural canvas observation

`poc-observe.mjs` serves the assembled trial and records baseline and edited UI status, independent ink bounds and edge contrasts, canvas pixel counts and dominant RGBA colors, and screenshots under `🗑️generated`. It checks the Width control and browser errors but does not assert rendered geometry. The separate `poc-smoke.mjs` remains the quantitative paint proof. Run with `repo tools exec --light node -- <ticket>/poc-observe.mjs <ticket>/🗑️generated/poc`.
