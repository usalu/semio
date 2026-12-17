# Browser Mixed Clipboard Journey

The narrow real product entry is the React S shell on a current, managed `stdio` + `stdio-office` component cut. The existing ticket `e2e-clipboard.ts` opens `formulaWorkbook()` through the real file picker and uses the public `e2e-harness.ts` / `e2e-workbook.ts` Playwright toolkit. It selects `Calc!A1:B3`, presses the platform copy shortcut, selects `D1`, and pastes: `D1:D3` and `E2:E3` are physically vacant while `E1` is an existing shared-string cell. This is a genuine mixed-vacancy rectangle with three numbers and three relocated shared-formula results. It checks display/formula source and an openpyxl / `formulas` saved-file oracle. The fixture is `e2e-fixture.ts:30–40`, interaction is `e2e-clipboard.ts:65–80`; its later separate cut/paste at 84–98 checks two undos. The current clipboard test does **not** undo/redo that mixed-vacancy paste, nor close and reopen its result or establish its autosave. The existing mixed copy later changes D1 and therefore is not itself a one-gesture undo assertion.

The smallest complete new browser check should reuse that same fixture and helper in one session: record the original D1:E3 values/formulas including E1 `Label`; select A1:B3, copy, select D1, paste once; wait for D1=2, E1 formula `=D1*2` and corresponding rows, and assert one new mutation/history gesture. Undo once and verify every original destination including the existing E1 text and vacancies, redo once and verify all six new cells/formulas. Obtain the actual catalog ID and wait for an acknowledgment tied to the latest mutation; close those exact imported windows, reopen that same ID through the catalog, and verify values, formula text and computed caches. Reload the page and reopen the same ID to distinguish durable local storage from an open in-memory owner; export/save only after this verification and compare openpyxl plus `formulas` using `oracle()` in `e2e-workbook.ts:11–18`. `e2e-journey.ts:154–209` already implements identity-bound close, catalog reopen, reload, and acknowledged terminal save. Its `retainedCatalogDocument` observes only `{id,name,persisted}` and does not by itself prove a newer paste revision was durably flushed: the new test must also establish a post-mutation persistence/commit acknowledgment or rely on the reload-and-readback result before reporting autosave success.

For the existing baseline (not the missing combined test), once a matched managed host is ready:

```sh
repo tools exec --light bun -- <ticket>/xlsx-acceptance.ts <served-S-url> clipboard-en clipboard-de
repo tools exec --light bun -- <ticket>/xlsx-acceptance.ts <served-S-url> journey-en journey-de
```

The acceptance runner itself invokes `repo scheduler run --class=test --peak-mb=1536 --language=en -- repo tools exec --light bun -- <ticket>/e2e-<step>.ts <locale> <served-url>`, writes per-run receipts under `🗑️generated/acceptance-runs`, and reports each step. `e2e-harness.ts` resolves the repository-managed Playwright/Chromium, boots the shell beacon, uses the `openArtifactFile` action and the program matrix. `e2e-workbook.ts` invokes the independent Python openpyxl/`formulas` oracle via the repo UV wrapper; both packages and browser binary must already be admitted. The established managed source-cut launcher is `repo dev playground stdio-xlsx react prototype --source-cut`; do not launch a duplicate host or substitute an unsealed old component. Both Office and Stdio components, the actual frontend activation, Store and paste worker must match the sealed source cut and renderer receipt. An existing host with a distinct version cannot prove these changes; the ticket does not establish a supported XLSX-only component shortcut. The React selectors use `[role=grid][aria-label=Calc]` and `data-table-cell-id`; this is not a WGPU acceptance.

The native Base `mounted_store` mixed-paste test is a separate preceding gate, not a browser result. No browser, managed host, build, source or product output was changed during this audit. The proposed combined journey is not presently an executable test: it must be authored and run after the native fixes are mounted and current source provenance is established.

## Staged combined test

`e2e-mixed-clipboard.ts` now implements the proposed journey. Its SHA-256 is `de79a4714ebc3702477ba8d7a7172d9378e0bede1024625609ca7171ca9d6210`. A repo-managed Bun syntax bundle passed and every relative import resolves. It has not been run in a browser and its readiness remains dependent on the matched host/component and mounted native fixes.

Run each locale through the scheduler after the correct shell is ready:

```sh
repo scheduler run --class=test --peak-mb=1536 --language=en -- repo tools exec --light bun -- <ticket>/e2e-mixed-clipboard.ts en <served-S-url>
repo scheduler run --class=test --peak-mb=1536 --language=en -- repo tools exec --light bun -- <ticket>/e2e-mixed-clipboard.ts de <served-S-url>
```

It does not mistake the catalog persisted flag for a newer mutation receipt: reload/reopen and state readback are the durability check. Its independent saved-file comparison runs only after that readback. The existing generic acceptance runner has not been modified to register this new step.

## Selector and source-range follow-up

`xlsx-acceptance.sh` now registers `mixed-clipboard-en` and `mixed-clipboard-de` in its existing scheduler-backed browser dispatch. The test requires an explicit locale, waits for the A1:B3 selection projection before copy, and checks original A1:B3 values, shared formulas, and cached values through the independent saved-file oracle after reload. The latest test SHA-256 is `80a60339b109ac290b60cd751bc9851296324bbec586a2f75ee30c85bb9637be`; the older hash above records the prior cut. Zsh parsing, both selector mappings, and a Bun syntax bundle passed. No browser run occurred.

```sh
repo tools exec --light python -- -c 'import subprocess; subprocess.run(["/bin/zsh", "<ticket>/xlsx-acceptance.sh", "<served-S-url>", "mixed-clipboard-en", "mixed-clipboard-de"], check=True)'
```
