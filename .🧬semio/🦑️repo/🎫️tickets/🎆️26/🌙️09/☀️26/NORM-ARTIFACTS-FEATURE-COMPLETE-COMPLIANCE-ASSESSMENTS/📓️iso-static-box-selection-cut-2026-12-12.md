# ISO Static Box Selection Cut

The first ISO-owned prerequisite is to extract the already-implemented IFC static-box input validation into a format-neutral selected-geometry owner. This changes neither factory registration nor STEP output. IFC must still call its original serializer and retain exactly the same error categories/messages and byte output; STEP can later consume the returned width/height/depth separately. The current Base source is held: **this is a proposed patch, not applied**.

Observed preimages (`20261212T181741156Z-32331-eilqlh`): editor root `69c45b2f0b38714b03d31277601b9dcac95cc059b46c2ac75e1c352be00052af`; IFC work `2a83087b7783f8d523b71e13069f898f0bd41b8dece00e2765319b8f2b4ef628`; existing IFC vector test `0265b7e1dd5a8e2701e9f3b6867999ef08d45541a9d7e23532ed87aa0e849c64`. Proposed `✏️editor/📐️static-box/🦀️.rs` did not exist. Re-read all preimages immediately before an eventual guarded apply; create the new file exclusively.

Test first: in `🎮️commands/📤️export-ifc-geometry/🧪️tests/🦀️.rs`, after constructing each existing fixture object, call `crate::static_box::dimensions(&object)`; assert its success equals the same `accepted` flag, and for `two-three-four` assert returned named order `[2.0, 3.0, 4.0]` and STEP Cartesian mapping `[width, depth, height] == [2.0, 4.0, 3.0]`. Keep the existing actual `GeometryIfcWork::selected` assertion and IFC bytes check. Add explicit NaN and infinity object cases in Rust (JSON cannot encode them). The shared helper will initially be absent, so run this focused test as the red witness once resource admission permits. Maintain 11 existing neutral cases, including bindings, reference, transform, Boolean, missing/extra dimension and negative/zero inputs.

Proposed new owner, newly authored code rather than a source copy:

```rust
use semio_s_artifact_norm_iso16757_model::part_2::{GeometryNode, GeometryObject};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BoxFault { Bindings, Shape, Dimensions, Missing, Invalid }

impl BoxFault {
    pub(crate) fn ifc_message(self) -> &'static str {
        match self {
            Self::Bindings => "IFC geometry receipt does not support parameter bindings",
            Self::Shape => "IFC geometry receipt requires a static root box",
            Self::Dimensions => "IFC geometry receipt requires exactly three box dimensions",
            Self::Missing => "IFC geometry box dimension is missing",
            Self::Invalid => "positive finite box dimensions required",
        }
    }
}

pub(crate) fn dimensions(object: &GeometryObject) -> Result<[f64; 3], BoxFault> {
    if !object.parameter_bindings.is_empty() { return Err(BoxFault::Bindings); }
    let Some(GeometryNode::Primitive { kind, parameters }) = &object.shape else { return Err(BoxFault::Shape); };
    if kind != "box" || parameters.len() != 3 { return Err(BoxFault::Dimensions); }
    let read = |name| parameters.get(name).copied().ok_or(BoxFault::Missing);
    let dimensions = [read("width")?, read("height")?, read("depth")?];
    if dimensions.iter().any(|value| !value.is_finite() || *value <= 0.0) { return Err(BoxFault::Invalid); }
    Ok(dimensions)
}
```

Mount that file privately from editor root. In `GeometryIfcWork::selected`, replace only the duplicated shape/bindings/dimension checks with `let [width, height, depth] = crate::static_box::dimensions(object).map_err(|fault| ValueError::literal(ValueRefusalKind::InvalidValue, fault.ifc_message()))?;`, then keep `BoxReceipt::new(width, height, depth)` and its existing error mapping. Remove its now-unused `GeometryNode` import. Crucially, finite extreme inputs may pass dimension admission and still be refused by IFC's fixed buffer or STEP's measured output cap; do not make admission a promise that serialization succeeds. Confirm actual serializer output bytes before and after for accepted vectors and normal IFC hosted fixture, not merely acceptance.

Independent preflight used the existing neutral corpus. A JS model checked all 11 cases, five non-finite/nonpositive witnesses and named-axis mapping (`20261212T181720463Z-28641-zsfrgw`); SQLite independently checked 11 JSON cases (`20261212T181729263Z-30066-tobvxn`). Neither executed the proposed Rust or verified byte identity. Paid STEP owner close tests, mounted original quota/retirement and download revision/ACK remain separate gates; no new grant, fake STEP output or source mutation occurred for this proposed selection cut.

Guarded patch prepared at `🗑️generated/iso-static-box-guarded.py`; final dry run `20261212T183358607Z-2359-54yk41` passed all five exact existing-file hashes and absent-new-owner check, printing four postimage hashes. It preserves the serializer bytes, original error strings and named width/height/depth call order; adds the shared 11-vector and nonfinite assertions. The user-provided independently validated 671-byte IFC preimage is SHA `796ce0eac4e6275cb4ade553225fda9bb243db815b9cfd2c0e9507a55a8d0e8c`. No production path was modified. On authorized application the script revalidates every source, exclusively creates the new owner and rechecks each edited preimage immediately before writing; these filesystem writes are not a cross-file atomic transaction. Native Rust typechecking and the actual post-apply IFC-byte comparison remain pending.
