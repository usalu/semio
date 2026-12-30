# Fixed-reference sweep station editing candidate

The ticket-only `fixedStationUpdates()` in `ifc-fixed-station-overlay.ts` requires the exact installed R302 fixed-reference geometry owners. It returns two guarded production source postimages, and does not change application UI or ordinary source. The existing Geometry station controls operate on the original official IFC4.3 fixture `fixed-reference-swept-area-solid.ifc`, #107 → #122 → #113. Only a sole directly represented Body and an exclusively owned product definition, representation and item are admitted. Mapped, shared, unsupported or parameter-valued trim, invalid gradient, insufficient fixed-reference conditioning, malformed geometry, non-finite/out-of-domain values and excessive span are refused.

The proof uses the real R302 `ifcFixedReferenceSteps` with its original policy, placement, geometry context, units, grants and cancellation to admit the current geometry; it then reads the same native gradient for length and curvature. It captures the current declared STARTPARAM and ENDPARAM typed length slots at indices 3 and 4. The existing revision, selection, stale proof, no-op and station UI flows remain the authority for submission. The event groups both replacements into one #113 entity modification and one history entry, rather than issuing duplicate entity modifications. An unchanged endpoint causes no edit.

The retained-source history owner has a separate, narrowly guarded six-argument IFCFIXEDREFERENCESWEPTAREASOLID path for one or both typed slots 3/4. It requires each requested slot to have its exact inverse preimage, nonnegative finite IFCLENGTHMEASURE wrappers and no unproved extra slot. It retains the existing point-by-distance and scalar-property paths. The actual splice emits only changed typed tokens; source bytes outside those tokens remain untouched. WebIFC 0.0.81 reads the exact edited #113 fields as 325 and 575. Its tessellator ignores these trim limits in this fixture and is not the geometry oracle.

- Language-neutral inputs `ifc-fixed-station-cases.json`; original red owner proof receipt `20261230T025938999Z-4058-075e1j`.
- Real owner/source/history tests and original sectioned-gradient regression: 6 tests, 41 assertions, receipt `20261230T031102689Z-39361-zc8ci5`. Includes 1/2 changed slots, no-op, raw preimage mismatch, shared/mapped refusal, cancellation, exact Undo/Redo.
- Strict TypeScript on virtual owners: `20261230T031052101Z-38868-v5lzlp`.
- Nine-asset candidate build: `20261230T030849612Z-32390-gf9d3q`.
- Exact compiled Chromium real-file test: `20261230T031014448Z-36966-y0vd2q`. It uses the actual station UI, checks German curvature refusal and English edit, changed raster, exact export and WebIFC values, saves/restores a local draft, and verifies byte-exact Undo/Redo after reload. Test `ifc-fixed-station-browser.test.ts` accepts `IFC_POC_TEST_DIR` for independently composed packages.

| IFC4.3 any root relative path | Before SHA-256 | After SHA-256 |
| --- | --- | --- |
| `🧪️prototype/section-station-edit.ts` | `c40a7f72fd015c79a1f5039c544f158f312886c3b846c31714f83d6778933d95` | `a4dfef75c945349d674e83bd86302054703568ab9008e82c13f889ce50954148` |
| `🧪️prototype/source-edits.ts` | `02699a2c8fe76b74fe9eeab155d63a47ea52afda7d0f235e74890a7faa27cdde` | `64d213de4793c8f834c7e32dce87a92cf816cb768955501453a3485ec7e777d1` |

Overlay `66641ab4e4f25f3338b670a89cb04e740b5a42789d4a49735c07d05ae81b8b43`; candidate owner helper `362f32b35ef6c2f20a16095f9d1e942b9a2b7760978d1737aeb948db9ad4ab86`; owner test `d399901543112b2c16721a73ac9a80966274b3dc6c4143d4b250ad73d18c2c2c`; browser test `c295df22e83584ae022845acf22f89dd6778617fc719d98a77d3d23c3a279a9e`; vectors `2f3c58aabe639c16f808f383fae88e816f23479bae0c302179a5e9e12035c384`.

Candidate has not been installed, registered in the managed suite, or tested in a separately composed release package. The proof currently computes a full temporary native mesh to reuse the existing preview admission, then evaluates the gradient again for its domain; this remains bounded and cancellable but costs additional work on Inspect and Apply. A future refactor could expose a common owned frame proof without weakening preview and authoring admission.
