# Signed mapped texture cross-engine audit

Physical R370 manifest SHA-256: `8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a`. Managed receipt `20261231T201709162Z-74352-bfss1r` is a mixed failure and does not establish cross-engine acceptance.

## Chromium

The occurrence pixel comparison passed before the rename assertion. The test filled the inspector name and pressed Tab, then expected the export to contain the replacement. The editor's `#apply` click owns the edit dispatch; focus loss does not commit it. The unmodified export in the receipt is therefore consistent with the draft never being applied, and is not evidence that a committed edit was lost.

The focused test now clicks Apply, waits for Undo to become available and Export enabled, checks exact replacement bytes, invokes Undo and waits for Undo disabled and Redo enabled before checking the original bytes. An optional `IFC_SIGNED_ENGINE` filter runs a single named engine; with no filter all three remain required. A managed Chromium rerun against the same physical manifest was submitted as `20261231T204634233Z-34546-xbottx`; its outcome is pending capacity, not a pass.

## Firefox

Playwright's bundled Firefox failed to launch because it could not find its profile folder; no product assertion ran. The existing `ifc-firefox-r359-explicit-port.ts` runs the locally installed stock Firefox via the owned BiDi driver, with an explicit loopback port and isolated, verified profile. This is a separate browser owner, not evidence that the bundled Playwright Firefox succeeded. A follow-up should adapt the signed mapped cases to that driver's followup controls, use its exact IFC download checker and compare the same 16 canvas pixels on both occurrence and type. It must retain the exact physical asset pin and should be run only under a managed browser reservation.

## WebKit

The occurrence pixel assertion failed before rename. Exact target colors are required. The receipt includes measured RGBA `[61,0,194,255]` and `[123,0,132,255]` where `[0,0,255,255]` was expected, and `[200,255,0,255]` and `[128,255,0,255]` where `[255,255,0,255]` was expected. These are substantial mixtures, not single-channel rounding errors. No tolerance has been introduced. The trace alone does not establish whether the blend arises from transformed pattern sampling, seams, canvas compositing or another WebKit behavior; isolate those using a controlled pattern and the same projected sample coordinates before choosing a renderer fix.

The aggregation wrapper's independent result-array issue is owned separately. This audit makes no claim about GPU acceptance or a successful Firefox or WebKit run.

## Stock Firefox follow-up

The ticket-local `ifc-firefox-signed-mapped-run.ts` extends the existing explicit-port stock Firefox owner without changing it. Its `ifc-firefox-signed-mapped.mjs` case requests the same two legal mapped fixture variants and exact 16-pixel occurrence and type comparisons, commits via Apply, checks Undo and correlates six exact native IFC downloads. Both new files passed Bun parsing. Managed run `20261231T204849294Z-42878-rcfsyf` is queued against the same physical manifest; execution and results remain pending. The separate corrected Chromium run remains independent.

## Corrected Chromium queue

The exact relative operand of the earlier Chromium request was separately rejected before Bun test execution by the repository guard in `20261231T205330960Z-89533-olzcog`. The original request `20261231T204634233Z-34546-xbottx` still showed only capacity waiting, with no browser start. Its exact repo run owner received SIGINT; its owner output records exit 130, and `repo run-record show` records `state: failed`, `verdict: finished`, `exitCode: 130`. One replacement with the absolute test path, same physical pin and Chromium-only filter is queued as `20261231T205353123Z-45158-lolo0o`. It has no test result yet. Stock Firefox and the mapped-box request were left untouched.
