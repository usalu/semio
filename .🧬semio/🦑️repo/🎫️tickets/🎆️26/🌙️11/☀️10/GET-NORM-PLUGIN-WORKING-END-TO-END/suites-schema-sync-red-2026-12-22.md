# schema-sync: red list per norm, 2026-12-22

Checker `🧪️tests/🧬️schema-sync/🐍️check.py --root <norm folder>`. A snapshot of one run; the norm sessions are editing.

| norm | missing proto type | missing GraphQL type | unreadable enum name | other rows |
|---|---|---|---|---|
| din18599 | 0 | 0 | 0 | 3 |
| en1990 | 0 | 0 | 8 | 0 |
| en1991 | 197 | 197 | 0 | 0 |
| en1992 | 0 | 0 | 13 | 0 |
| en1994 | 1 | 1 | 0 | 0 |
| en1995 | 0 | 0 | 1 | 0 |
| en1996 | 84 | 84 | 0 | 0 |
| en1998 | 0 | 0 | 1 | 0 |
| en1999 | 0 | 0 | 1 | 0 |
| ⚖️compliance | 0 | 0 | 0 | 22 |

## din18599

- optional: `din18599:🧬️schema ThermalZone [rust]`: thermalMassClass: json optional=True rust optional=False
- optional: `din18599:🧬️schema ThermalZone [ts]`: thermalMassClass: json optional=True ts optional=False
- optional: `din18599:🧬️schema ThermalZone [graphql]`: thermalMassClass: json optional=True graphql optional=False

## en1990

- proto names these enums, which no proto file of the artifact declares (8): DistributionKind, En1990RowOp, ImportanceClass, InspectionLevel, PermanentKind, StructureKind, SupervisionLevel, TestDistribution

## en1991

- declared by no `.proto` and no `.graphql` of the artifact (197): En1991AccidentalCaseDelta, En1991AccidentalCaseInsertion, En1991AccidentalCaseModification, En1991AccidentalCasePatch, En1991AccidentalCaseRelocation, En1991AccidentalCaseRemoval, En1991BridgeLaneDelta, En1991BridgeLaneInsertion, En1991BridgeLaneModification, En1991BridgeLanePatch, En1991BridgeLaneRelocation, En1991BridgeLaneRemoval, En1991BulkSolidDelta, En1991BulkSolidInsertion, En1991BulkSolidModification, En1991BulkSolidPatch, En1991BulkSolidRelocation, En1991BulkSolidRemoval, En1991ConstructionLoadDelta, En1991ConstructionLoadInsertion, En1991ConstructionLoadModification, En1991ConstructionLoadPatch, En1991ConstructionLoadRelocation, En1991ConstructionLoadRemoval, En1991ConstructionStageDelta, En1991ConstructionStageInsertion, En1991ConstructionStageModification, En1991ConstructionStagePatch, En1991ConstructionStageRelocation, En1991ConstructionStageRemoval, En1991CraneHoistDelta, En1991CraneHoistInsertion, En1991CraneHoistModification, En1991CraneHoistPatch, En1991CraneHoistRelocation, En1991CraneHoistRemoval, En1991DerailmentCaseDelta, En1991DerailmentCaseInsertion, En1991DerailmentCaseModification, En1991DerailmentCasePatch, En1991DerailmentCaseRelocation, En1991DerailmentCaseRemoval, En1991DustExplosionDelta, En1991DustExplosionInsertion, En1991DustExplosionModification, En1991DustExplosionRelocation, En1991DustExplosionRemoval, En1991DynamicElementDelta, En1991DynamicElementInsertion, En1991DynamicElementModification, En1991DynamicElementPatch, En1991DynamicElementRelocation, En1991DynamicElementRemoval, En1991ExecutionImperfectionDelta, En1991ExecutionImperfectionInsertion, En1991ExecutionImperfectionModification, En1991ExecutionImperfectionPatch, En1991ExecutionImperfectionRelocation, En1991ExecutionImperfectionRemoval, En1991FallingLoadDelta, En1991FallingLoadInsertion, En1991FallingLoadModification, En1991FallingLoadPatch, En1991FallingLoadRelocation, En1991FallingLoadRemoval, En1991FatigueModelDelta, En1991FatigueModelInsertion, En1991FatigueModelModification, En1991FatigueModelRelocation, En1991FatigueModelRemoval, En1991FloorDelta, En1991FloorInsertion, En1991FloorModification, En1991FloorPatch, En1991FloorRelocation, En1991FloorRemoval, En1991FootbridgeDelta, En1991FootbridgeInsertion, En1991FootbridgeModification, En1991FootbridgePatch, En1991FootbridgeRelocation, En1991FootbridgeRemoval, En1991HelicopterLandingDelta, En1991HelicopterLandingInsertion, En1991HelicopterLandingModification, En1991HelicopterLandingPatch, En1991HelicopterLandingRelocation, En1991HelicopterLandingRemoval, En1991ImpactActionDelta, En1991ImpactActionInsertion, En1991ImpactActionModification, En1991ImpactActionPatch, En1991ImpactActionRelocation, En1991ImpactActionRemoval, En1991InternalExplosionDelta, En1991InternalExplosionInsertion, En1991InternalExplosionModification, En1991InternalExplosionPatch, En1991InternalExplosionRelocation, En1991InternalExplosionRemoval, En1991LoadDispersalDelta, En1991LoadDispersalInsertion, En1991LoadDispersalModification, En1991LoadDispersalPatch, En1991LoadDispersalRelocation, En1991LoadDispersalRemoval, En1991LocalFireDelta, En1991LocalFireInsertion, En1991LocalFireModification, En1991LocalFireRelocation, En1991LocalFireRemoval, En1991PlacementDelta, En1991PlacementInsertion, En1991PlacementModification, En1991PlacementPatch, En1991PlacementRelocation, En1991PlacementRemoval, En1991RailDerailmentDelta, En1991RailDerailmentInsertion, En1991RailDerailmentModification, En1991RailDerailmentRelocation, En1991RailDerailmentRemoval, En1991RailDynamicDelta, En1991RailDynamicInsertion, En1991RailDynamicModification, En1991RailDynamicPatch, En1991RailDynamicRelocation, En1991RailDynamicRemoval, En1991RailLoadGroupDelta, En1991RailLoadGroupInsertion, En1991RailLoadGroupModification, En1991RailLoadGroupRelocation, En1991RailLoadGroupRemoval, En1991RoofDelta, En1991RoofInsertion, En1991RoofModification, En1991RoofPatch, En1991RoofRelocation, En1991RoofRemoval, En1991RoofSurfaceDelta, En1991RoofSurfaceInsertion, En1991RoofSurfaceModification, En1991RoofSurfacePatch, En1991RoofSurfaceRelocation, En1991RoofSurfaceRemoval, En1991RotatingMachineDelta, En1991RotatingMachineInsertion, En1991RotatingMachineModification, En1991RotatingMachinePatch, En1991RotatingMachineRelocation, En1991RotatingMachineRemoval, En1991SelfWeightElementDelta, En1991SelfWeightElementInsertion, En1991SelfWeightElementModification, En1991SelfWeightElementPatch, En1991SelfWeightElementRelocation, En1991SelfWeightElementRemoval, En1991SnowGuardDelta, En1991SnowGuardInsertion, En1991SnowGuardModification, En1991SnowGuardRelocation, En1991SnowGuardRemoval, En1991SpecialVehicleDelta, En1991SpecialVehicleInsertion, En1991SpecialVehicleModification, En1991SpecialVehiclePatch, En1991SpecialVehicleRelocation, En1991SpecialVehicleRemoval, En1991SupportCollisionDelta, En1991SupportCollisionInsertion, En1991SupportCollisionModification, En1991SupportCollisionRelocation, En1991SupportCollisionRemoval, En1991ThermalSectionDelta, En1991ThermalSectionInsertion, En1991ThermalSectionModification, En1991ThermalSectionPatch, En1991ThermalSectionRelocation, En1991ThermalSectionRemoval, En1991TieRunDelta, En1991TieRunInsertion, En1991TieRunModification, En1991TieRunPatch, En1991TieRunRelocation, En1991TieRunRemoval, En1991WindBridgeDelta, En1991WindBridgeInsertion, En1991WindBridgeModification, En1991WindBridgePatch, En1991WindBridgeRelocation, En1991WindBridgeRemoval, En1991WindFaceDelta, En1991WindFaceInsertion, En1991WindFaceModification, En1991WindFacePatch, En1991WindFaceRelocation, En1991WindFaceRemoval

## en1992

- proto names these enums, which no proto file of the artifact declares (13): ActionKind, ActionSource, BarBend, BarPosition, CementClass, ColumnPosition, ExposureClass, FireRating, MemberKind, PsiCategory, SlabFireSystem, SupportCondition, TightnessClass

## en1994

- declared by no `.proto` and no `.graphql` of the artifact (1): ColumnAction

## en1995

- graphql names these enums, which no graphql file of the artifact declares (1): PrestressBarProduct

## en1996

- declared by no `.proto` and no `.graphql` of the artifact (84): En1996BarDelta, En1996BarInsertion, En1996BarModification, En1996BarPatch, En1996BarRelocation, En1996BarRemoval, En1996ChaseDelta, En1996ChaseInsertion, En1996ChaseModification, En1996ChasePatch, En1996ChaseRelocation, En1996ChaseRemoval, En1996ConcentratedDelta, En1996ConcentratedInsertion, En1996ConcentratedModification, En1996ConcentratedPatch, En1996ConcentratedRelocation, En1996ConcentratedRemoval, En1996ConfinedDelta, En1996ConfinedInsertion, En1996ConfinedModification, En1996ConfinedPatch, En1996ConfinedRelocation, En1996ConfinedRemoval, En1996FlangeDelta, En1996FlangeInsertion, En1996FlangeModification, En1996FlangePatch, En1996FlangeRelocation, En1996FlangeRemoval, En1996JointDelta, En1996JointInsertion, En1996JointModification, En1996JointPatch, En1996JointRelocation, En1996JointRemoval, En1996LintelDelta, En1996LintelInsertion, En1996LintelModification, En1996LintelPatch, En1996LintelRelocation, En1996LintelRemoval, En1996LoadCaseDelta, En1996LoadCaseInsertion, En1996LoadCaseModification, En1996LoadCasePatch, En1996LoadCaseRelocation, En1996LoadCaseRemoval, En1996OpeningDelta, En1996OpeningInsertion, En1996OpeningModification, En1996OpeningPatch, En1996OpeningRelocation, En1996OpeningRemoval, En1996PierDelta, En1996PierInsertion, En1996PierModification, En1996PierPatch, En1996PierRelocation, En1996PierRemoval, En1996PlacementDelta, En1996PlacementInsertion, En1996PlacementModification, En1996PlacementPatch, En1996PlacementRelocation, En1996PlacementRemoval, En1996PrestressDelta, En1996PrestressInsertion, En1996PrestressModification, En1996PrestressPatch, En1996PrestressRelocation, En1996PrestressRemoval, En1996TieDelta, En1996TieInsertion, En1996TieModification, En1996TiePatch, En1996TieRelocation, En1996TieRemoval, En1996WallDelta, En1996WallInsertion, En1996WallModification, En1996WallPatch, En1996WallRelocation, En1996WallRemoval

## en1998

- graphql names these enums, which no graphql file of the artifact declares (1): DeGroundCombo

## en1999

- graphql names these enums, which no graphql file of the artifact declares (1): SupportCondition
- proto names these enums, which no proto file of the artifact declares (1): SupportCondition

## ⚖️compliance

- type: `shared:⚖️compliance:⚖️compliance/🧰️design-case/🧬️schema InputSpec [proto]`: example: type json=scalars proto=number
- type: `shared:⚖️compliance:⚖️compliance/🧬️schema Quantity [rust]`: kind: enum members json=['Dimensionless', 'Length', 'Area', 'Volume', 'Mass', 'Time', 'Temperature', 'Force', 'Pressure', 'Stress', 'Moment', 'Energy', 'Power', 'ThermalConductivity', 'ThermalResistance', 'HeatTransferCoefficient', 'AirPermeability', 'Ventilat
- fields: `shared:⚖️compliance:⚖️compliance/🧬️schema CheckResult [rust]`: json-only=[] rust-only=['evidenceOnly']
- order: `shared:⚖️compliance:⚖️compliance/🧬️schema PartVerdict [rust]`: json=['part', 'pass', 'warning', 'fail', 'notApplicable', 'unverified', 'worstUtilization', 'complies', 'info'] rust=['part', 'pass', 'warning', 'fail', 'notApplicable', 'unverified', 'info', 'worstUtilization', 'complies']
- bounds: `shared:⚖️compliance:⚖️compliance/🧬️schema PartVerdict [rust]`: pass: json bounds=(0, None) rust u32=(0, 4294967295)
- bounds: `shared:⚖️compliance:⚖️compliance/🧬️schema PartVerdict [rust]`: warning: json bounds=(0, None) rust u32=(0, 4294967295)
- bounds: `shared:⚖️compliance:⚖️compliance/🧬️schema PartVerdict [rust]`: fail: json bounds=(0, None) rust u32=(0, 4294967295)
- bounds: `shared:⚖️compliance:⚖️compliance/🧬️schema PartVerdict [rust]`: notApplicable: json bounds=(0, None) rust u32=(0, 4294967295)
- bounds: `shared:⚖️compliance:⚖️compliance/🧬️schema PartVerdict [rust]`: unverified: json bounds=(0, None) rust u32=(0, 4294967295)
- bounds: `shared:⚖️compliance:⚖️compliance/🧬️schema PartVerdict [rust]`: info: json bounds=(0, None) rust u32=(0, 4294967295)
- order: `shared:⚖️compliance:⚖️compliance/🧬️schema CheckReportSummary [rust]`: json=['total', 'pass', 'warning', 'fail', 'notApplicable', 'unverified', 'worstUtilization', 'complies', 'parts', 'info'] rust=['total', 'pass', 'warning', 'fail', 'notApplicable', 'unverified', 'info', 'worstUtilization', 'complies', 'parts']
- bounds: `shared:⚖️compliance:⚖️compliance/🧬️schema CheckReportSummary [rust]`: total: json bounds=(0, None) rust u32=(0, 4294967295)
- bounds: `shared:⚖️compliance:⚖️compliance/🧬️schema CheckReportSummary [rust]`: pass: json bounds=(0, None) rust u32=(0, 4294967295)
- bounds: `shared:⚖️compliance:⚖️compliance/🧬️schema CheckReportSummary [rust]`: warning: json bounds=(0, None) rust u32=(0, 4294967295)
- bounds: `shared:⚖️compliance:⚖️compliance/🧬️schema CheckReportSummary [rust]`: fail: json bounds=(0, None) rust u32=(0, 4294967295)
- bounds: `shared:⚖️compliance:⚖️compliance/🧬️schema CheckReportSummary [rust]`: notApplicable: json bounds=(0, None) rust u32=(0, 4294967295)
- bounds: `shared:⚖️compliance:⚖️compliance/🧬️schema CheckReportSummary [rust]`: unverified: json bounds=(0, None) rust u32=(0, 4294967295)
- bounds: `shared:⚖️compliance:⚖️compliance/🧬️schema CheckReportSummary [rust]`: info: json bounds=(0, None) rust u32=(0, 4294967295)
- numbering: `shared:⚖️compliance QuantityKind [proto]`: 🧪️tests/🔬️check-report-fixture/quantity-enum-wire.test.ts: EnergyPerArea is 20, .proto says nothing
- numbering: `shared:⚖️compliance QuantityKind [proto]`: 🧪️tests/🔬️check-report-fixture/quantity-enum-wire.test.ts: PowerPerPerson is 21, .proto says nothing
- numbering: `shared:⚖️compliance QuantityKind [proto]`: 🧪️tests/🔬️check-report-fixture/quantity-enum-wire.test.ts: FanPower is 22, .proto says nothing
- numbering: `shared:⚖️compliance QuantityKind [proto]`: 🧪️tests/🔬️check-report-fixture/quantity-enum-wire.test.ts: MassPerArea is 23, .proto says nothing
