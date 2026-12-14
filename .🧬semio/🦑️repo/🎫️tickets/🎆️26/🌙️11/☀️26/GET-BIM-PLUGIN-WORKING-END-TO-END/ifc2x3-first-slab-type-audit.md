# IFC2X3 first slab type audit

IfcOpenShell 0.8.4 IFC2X3 schema introspection confirms IfcSlabType has ten attributes with mandatory OwnerHistory and PredefinedType, IfcMaterialLayer has Material, LayerThickness and IsVentilated, and IfcMaterialLayerSet has the nonempty list and optional name. The staged row shapes match these signatures. IfcPropertySet has five attributes and required nonempty HasProperties. Run 20261213T091249487Z-76374-8jveqf. This is a static shape check, not validation of a generated IFC2X3 output.

The held IFC4 House source-derived type is st-floor-30, Floor Slab 30, with ordered layers Cement Screed 0.07, Mineral Wool 0.03 and Reinforced Concrete 0.2; LayerFunctions is Finish,Insulation,Structure. These are all positive. The staged IFC2X3 first and subsequent layer code forwards raw thickness through the decimal encoder without an explicit positivity guard. IFC2X3 declares LayerThickness as IfcPositiveLengthMeasure: a zero or negative authored value therefore needs to be rejected before publication or independently proven impossible by source validation; this does not block the House fixture.

The extra owner lookup compares one key byte per step. Material search traverses one candidate or byte per state update and has an explicit combined extent cap of 48. A terminal material lookup replays through a read-only receipt, permitting the occurrence to charge its later phase or ready flag on a separate one-item turn. No additional definite compile error or 64-work stall was established by this static read. The fixture and transitive work costs remain unexecuted and unverified.

## Repeated slab successor review

Read-only inspection of house-paid-ifc2x3-all-three-slab-types-delta found no additional definite borrow/type error or 64-work stall. The successor accessor exposes an ordinal only when its scope is bound, so the wrapper repeatedly calls bind_step through its retained ordinal, armed, and prior layer-set receipt phases before calling step. The sealed proof replays the bound source ordinal and issued property. The occurrence lends the first/next proof independently of its mutable extra and roots fields. Material and layer receipts are separately retried. Full nested work costs, actual compilation and fixture execution remain unverified.

## IFC2X3 roof proxy replay

IfcOpenShell 0.8.4 IFC2X3 schema introspection confirms IfcBuildingElementProxyType has ten attributes; ElementType is optional IfcLabel at index 8 and USERDEFINED is a valid mandatory PredefinedType at index 9. The corrected roof replay delta checks V::Str("RoofType") in that eighth-index slot and USERDEFINED in the ninth, matching the staged ten-field row shape. The owner and property set are explicitly checked. This is a static shape/replay check, not a compiled execution (run 20261213T093622400Z-83277-kcs8g4).
