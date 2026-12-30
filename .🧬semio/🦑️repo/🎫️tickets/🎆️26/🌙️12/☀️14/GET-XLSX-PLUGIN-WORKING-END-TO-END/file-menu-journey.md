# Receipt-pinned XLSX File menu journey

`file-menu-journey.ts` is an additive standalone EN/DE browser journey for the current desktop shell. It opens a neutral first workbook with the existing picker harness, changes `A1` without pressing Enter, then uses F10 to focus File, Down to open it and Escape to dismiss it. It invokes the actual File ▸ Save File entry by the current `saveArtifactFile` menu item ID and checks the downloaded workbook with the existing independent openpyxl oracle: the dirty edit and untouched `B1` must both survive. It then stages a distinct workbook and invokes File ▸ Open File through the current `openArtifactFile` menu item, waiting for the second grid and its authored value. The menu entries come from `natural_file_command_definitions` in `🧰️framework/🔨️modules/🛂️manifest/🕹️actions/🗃️utility-tool-and-document-actions/🦀️.rs`, and the F10/Escape route is in `📺️renderer/🧑‍🎨engine/🧱️elements/🍔️MenuBar/🟦️.tsx` and its ContextMenu controller.

This subset tests the **natural-file download** command, not the distinct local-document `Mod+S` Save command. It does not claim coverage of File ▸ New, Recent Documents, rename, cancellation of an OS picker, compact/mobile menu or in-flight operation cancellation. The first workbook is staged through the harness; the second is opened through the actual menu. The fixture is Transitional: the default app is Transitional and `XLSX_DIALECT=base` selects wildcard Base; Strict is refused until a matching fixture exists.

List the three assertions without a browser:

```sh
node --experimental-strip-types "$T/file-menu-journey.ts" --list
```

Run only after serving the exact candidate and obtaining the SHA-256 of its `.semio-site.json`:

```sh
XLSX_ORACLE_PYTHON="$PWD/.venv/bin/python" repo tools exec --light bun -- "$T/file-menu-journey.ts" en de --url=http://127.0.0.1:6290/ --receipt-sha256="$RECEIPT_SHA256"
```

A receipt is mandatory and checked before any browser session and again after each locale; verdicts, downloads and failure screenshots are written under `🗑️generated/file-menu-journey`. The existing broad journey specifications are untouched.

Cheap verification in this pass: `node --check` accepted the journey; `file-menu-journey-check.mjs` validated `file-menu-journey.json` against its schema, discovered the three steps, verified unpinned invocation is refused, rejected obsolete grid selectors, and checked current File/menu item declarations. The cached Bun fixture writer produced both exact workbook inputs. Openpyxl independently read them and the same saved-file oracle accepted a simulated edited workbook while rejecting the original unchanged workbook. **No browser journey was run** and no served candidate or receipt was supplied; the simulated export is not an application export and establishes no mounted menu, dirty-focus or save behavior.
