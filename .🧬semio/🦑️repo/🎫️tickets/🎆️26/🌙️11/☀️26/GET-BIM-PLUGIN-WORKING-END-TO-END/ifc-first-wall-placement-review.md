# IFC First Wall Placement Review

Read-only review of storey proof SHA e26671b6dd0835e7fd435d871d5f5f827e13125200996381d4624df292de74b7 and placement SHA 2727f7873af020a61693d77ded65e4ebfd5b01b23f4236d0d93f2268539d626d. No build.

No concrete custody or retirement defect was found in the inspected carrier path. The ordinal lookup checks wall 0, levels, source, operation, generation, parent, live lease and revision. The carrier forwards that ordinal to its source-bound bootstrap, which resolves its own storey receipt and validates its writer-local face, parent and axis rows; replay verifies the placement arguments. The lower writer deliberately accepts a raw ordinal, so the carrier proof must remain mandatory in any swept integration.

The staged fixture includes denied and one-retained-item turns and replay but was not run. Parent, repeated face validation and writer each consume work; one retained item does not imply one work unit. Cancellation and paid retirement require runtime verification.
