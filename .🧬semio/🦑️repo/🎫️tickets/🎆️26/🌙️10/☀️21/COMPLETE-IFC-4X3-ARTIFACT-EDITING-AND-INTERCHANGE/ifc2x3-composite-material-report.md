# IFC2X3 material source authority during composite preview

A checked-in IFC2X3 ceiling contains an authored composite sweep and an existing layer-based material association. The test verifies the original source hash and creates one controlled variant by changing relation #233 for covering #104 from layered assignment #105 to existing bare material #13. The edit then replaces the bare material with existing #25. The variant provides a singleton direct relationship while retaining exactly the original curved body.

The exact R332 package rendered the sampled body, but the composite open path constructed a graph-only owner. It did not expose the material edit for the variant. The normal IFC2X3 open had already switched to an owner bound to the exact source. The composite open can use that same owner and the returned model without an additional decode. Its geometry admission and native edit share the same source identity.

Chromium verified the variant’s sampled body, one-token export, active geometry focus and exact Undo. The two unchanged original ceiling fixtures still rendered with the localized approximation disclosure and exported the original IFC bytes. WebIFC 0.0.81 independently reopened the browser exports and confirmed the preserved covering, relation membership and geometry, with material #13 changing to #25.

| Evidence | Managed run |
| --- | --- |
| Exact R332 red on the missing source-bound material edit | `20261230T083723605Z-33428-q5as3t` |
| Virtual production build and strict TypeScript | `20261230T083744833Z-36031-3cgzxe`, `20261230T083744833Z-36032-m2ovqv` |
| Exact compatible Chromium candidate and original controls | `20261230T083814326Z-39531-rq4dv4` |
| Direct Chromium IFC captures and independent WebIFC | `20261230T083905528Z-45961-g9cx4r`, `20261230T083914780Z-46991-ykluba` |
| Stock Firefox exact native export, Undo and Redo in both languages | `20261230T084356481Z-86458-3ver53` |

The isolated candidate inventory is `24e2c100e62546222d15fe7a3d48304c2bdec4e3bbfaca39e723de3f2fcd8c22`. The ordinary source and Pages checkout still follow the release sweep and verified installer gates.

The ordinary R333 build independently reproduced the same inventory after guarded source installation. The full regression is running. Chromium also verified the real R332 to R333 offline draft handoff across the changed worker, with exact Undo (`20261230T084829681Z-14436-7g5ai8`).
