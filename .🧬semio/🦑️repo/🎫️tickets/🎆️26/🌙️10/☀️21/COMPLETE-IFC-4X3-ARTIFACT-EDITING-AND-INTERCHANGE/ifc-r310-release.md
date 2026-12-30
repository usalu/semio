# R310 private IFC2X3 material editing

R310 was staged and separately verified, then the checkout returned to known-good R309 after the full R310 sweep reported a Properties panel timeout. Its exact nine-asset manifest is `d4e2e4074c62f53652113cbc1f15f813c7b53e3a77d422a352a696d141d293fc` and the payload totals 6,698,406 bytes. Two independently composed builds, a third build through the shared release wrapper, the ordinary-source package and the checkout reproduced the same assets.

The Material panel inspects the selected IFC2X3 occurrence. Renaming requires a directly associated bare IfcMaterial and verifies that the occurrence owns the sole relationship at the inspected revision. Shared and ambiguous material names are read-only. The material name and any unrelated unsaved property draft remain available when another edit advances the revision. The form requires fresh inspection after an unrelated edit, and recognizes a successful commit to its own inspected material.

The original IFC2X3 Architecture fixture contains slab #44, direct association #51 and IfcMaterial #52. A rename changes only the material's authored STEP label. Native and WebIFC reopen the result, and WebIFC verifies the slab's unchanged vertices, triangle indices and placement. Stock Firefox confirms exact pre-edit export, rename, Undo and Redo with identical canvas pixels.

The first candidate showed an incorrect stale status after its own successful commit on a resumed draft. Independent Chromium reproduced that failure (`20261230T041343494Z-32283-k30r9k`). The corrected candidate verifies the accepted material and value before clearing its draft.

| Evidence | Managed run |
| --- | --- |
| Native owner and independent WebIFC on installed source, six cases and 4,143 assertions | `20261230T041850514Z-46638-axmker` |
| Exact combined Chromium, 21 cases and 112 assertions including stale recovery, unrelated drafts, worker custody, shared refusal, German mobile, and a five-second network interruption | `20261230T041751897Z-43735-k3kdj0` |
| Stock Firefox 162.0.1 exact native source, rename and history | `20261230T041609379Z-39384-xb1abp` |
| Strict TypeScript on candidate and ordinary source | `20261230T041437687Z-35008-yqd5s2`, `20261230T041843423Z-46273-bgejlp` |
| Independent package authentication and exact ordinary-source closure | `20261230T041751891Z-43734-ghsiw1`, `20261230T041850523Z-46637-0dt21x` |
| Eight guarded paths and installation | `6cc4f26bd86c908c450bf60ec458a296839b61aadfb84d48960d6975b1d54f51`, `20261230T041826187Z-45426-ecq7ak` |
| Actual Pages checkout served in Chromium, 10 cases and 37 assertions before restoration | `20261230T041916278Z-47816-v72zj7` |
| Staged Pages checkout and separate byte audit | `20261230T041857591Z-46931-mho0am`, `20261230T041916279Z-47817-xh21b4` |

The R310 sweep reported an unset-property visibility timeout on the selected entity at `ifc-unset-browser.test.ts:34`. Independently run exact R310 and R309 each passed the same three cases and 42 assertions in `20261230T042423234Z-64199-g25ca6` and `20261230T042423319Z-64197-mg5wla`. R309 was restored and separately audited in `20261230T042430916Z-64707-selwhb` and `20261230T042449771Z-65506-g7t73x`. The matching 29-case slice then passed on R310 and R309 when replayed concurrently (`20261230T042609589Z-69188-ly6f6i` and `20261230T042609582Z-69187-p15pzx`). A separate diagnostic attempted the property action 36 times on R310 across both languages and all three fixture variants without reproducing the timeout (`20261230T042557819Z-68584-hwfh2l`). The R310 verifier accepted all 435 cases, 19,309 assertions and 272 files after replaying slice 5 in `20261230T042609589Z-69188-ly6f6i`. The original batch and replay were verified together in `20261230T042954647Z-80612-12wair`. R309 remains in Pages while the next exact candidate runs a fresh full sweep. The previous R309 package passed all 418 registered cases. [R309 release](ifc-r309-release.md) · [Material ownership audit](ifc2x3-direct-material-audit.md) · [Production gates](ifc-production-gates.md)
