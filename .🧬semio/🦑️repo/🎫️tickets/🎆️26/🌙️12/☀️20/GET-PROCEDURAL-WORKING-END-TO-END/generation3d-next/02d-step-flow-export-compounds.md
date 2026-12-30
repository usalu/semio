# 02d · flow retained STEP export of compounds

`StepWriteSource` carries the solids of one shape; `StepWrite` writes each solid once (up to 64) with one product per solid. Flow `ExportStep` accepts compounds through `with_original_exchange_solids`. Single-solid output is unchanged.

Limits: more than 64 solids, and the writer's existing face/edge/void restrictions per solid, still refuse; its fixed 2048-entry edge and vertex index may fill before 64 complex solids.

Unverified. Needs: step-geometry (`retained-units.rs`), brep engine, session, flow brep `original-exchange`, `iso-box-paid`. Stack: after 16b.
