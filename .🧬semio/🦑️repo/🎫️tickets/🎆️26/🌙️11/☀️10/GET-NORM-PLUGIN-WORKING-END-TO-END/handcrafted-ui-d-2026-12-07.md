# Handcrafted UIs, Stream D (EN 1990 and EN 1991), 2026-12-07

## Result

Both norms replace the generic five-window shell with a handcrafted workspace, in the editor and in the read-only viewer, declared with the shared `Workspace` building block and registered with `register_workspace(false | true, &workspace)` when the app is created. The mode argument of the shell layout request is being added by the seam agent; the workspace code does not depend on it.

| Norm | Modes | Signature windows |
| --- | --- | --- |
| EN 1990 | Combinations, Reliability, Fatigue | combination matrix (actions by combinations, gamma and psi, editable cells), reliability panel (CC, RC, K_FI, target beta against computed beta), fatigue spectra (stress range, cycles, N, n/N, Miner sum D), actions |
| EN 1991 | Imposed, Snow, Wind, Thermal and accidental | imposed category table (q_k, Q_k, floors), snow roof (zone, s_k, mu1, mu2, roof section drawing with drift), wind zones A to J (c_pe over the loaded area, q_p, w_e), thermal and accidental actions |

Per mode and per device class (desktop, tablet, mobile) there is a separate window tree. The viewer workspace drops the outliner and properties windows and renders the same signature windows with no controller, so it carries no command.

## Where

- Shared neutral row helpers (context, number, insert, remove, choice, step and table rows), one file mounted by `#[path]` into both norms: `🗿️artifacts/🖐️handcrafted-rows/🦀️.rs`.
- EN 1990 module: `⚖️en1990/…/✳️any/🖐️handcrafted` (root, `⚓️actions`, `🧮️combination-matrix`, `🛡️reliability-panel`, `🔄️fatigue-spectra`).
- EN 1991 module: `🏋️en1991/…/✳️any/🖐️handcrafted` (root, `🏢️imposed-categories`, `❄️snow-roof`, `🌬️wind-zones`, `🌡️thermal-accidental`).
- Snow roof section diagram (monopitch, duopitch, multi-span, cylindrical, flat with drift; mu1, mu2, mu3 load arrangements; text alternative and table twin through the diagram contract): `🏋️en1991/…/🎬️scene/📈️diagrams/❄️snow-shape`, picked by the snow window next to the coefficient table.
- Editors and viewers mount the module with `#[path = "../🖐️handcrafted/🦀️.rs"]`; their windows moved from `🎭️modes/…/🪟️windows` to `🪟️windows` and the generic edit and view mode definitions, layouts and tests were deleted.

## Tests

- Language-agnostic fixtures `🧪️tests/🖐️handcrafted/🔣️.json` under each of the four apps (modes, windows per mode, signature windows, bodies).
- Rust tests `🧪️tests/🖐️handcrafted/🦀️.rs` per app: workspace against fixture (`Workspace::disagreement`), declared modes, windows and bodies of the app definition, en and de vocabulary of every signature window, commands emitted by the editing windows (setField, insertItem) and none by the read-only windows, target beta and verdict, c_pe interpolation, category stepping.

## Decisions and limits

- Overrides of the annex gamma and psi factors follow the existing event-sourced path: the annex value shows, an "Override" row inserts a `factorOverrides` entry, then the value is an editable `factorOverrides[id=…].value` row with a remove row.
- Imposed categories and wind zones are stepped with previous and next rows (`setField`) because 22 categories or ten zones per row would exceed the 32-item list budget.
- Until the seam agent lands the mode argument, `workspace_layout_choice` serves the default mode layout only.
- Verification status is in the chat report.
