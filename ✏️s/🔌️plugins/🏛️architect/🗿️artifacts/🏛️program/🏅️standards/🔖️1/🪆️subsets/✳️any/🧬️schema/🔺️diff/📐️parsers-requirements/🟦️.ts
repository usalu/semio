/** 📐️ ProgramSnapshot diff schema: the parsers of the requirement registers (accessibility to wayfinding). */
import { architectProgramDiffGuardArray, architectProgramDiffGuardClosed, architectProgramDiffGuardInteger, architectProgramDiffGuardObject, architectProgramDiffGuardString } from "../🛡️guard/🟦️.ts";
import type { ProgramAccessibilityDelta, ProgramCommunicationDelta, ProgramCostsDelta, ProgramDeliveryDelta, ProgramEnvironmentalDelta, ProgramEquipmentDelta, ProgramFlexibilityDelta, ProgramGrowthDelta, ProgramHumanFactorsDelta, ProgramInformationDelta, ProgramInfrastructureDelta, ProgramOperationsDelta, ProgramOrganizationalDelta, ProgramPrivacyDelta, ProgramRegulatoryDelta, ProgramResilienceDelta, ProgramResourcesDelta, ProgramSafetyDelta, ProgramSchedulesDelta, ProgramSecurityDelta, ProgramServicesDelta, ProgramSiteContextDelta, ProgramStorageDelta, ProgramSustainabilityDelta, ProgramWayfindingDelta } from "../📋️deltas-requirements/🟦️.ts";
import { parseAccessibilityRequirement, parseCommunicationRequirement, parseCostRequirement, parseDeliveryConstraint, parseEnvironmentalRequirement, parseEquipment, parseFlexibilityRequirement, parseGrowthPlan, parseHumanFactorRequirement, parseInformationRequirement, parseInfrastructureRequirement, parseOperationalRequirement, parseOrganizationalRequirement, parsePrivacyRequirement, parseRegulatoryRequirement, parseResilienceRequirement, parseResource, parseSafetyRequirement, parseScheduleRequirement, parseSecurityRequirement, parseServiceRequirement, parseSiteContext, parseStorageRequirement, parseSustainabilityRequirement, parseWayfindingRequirement } from "../../🟦️.ts";

export type AccessibilityRequirementPatch = Readonly<Record<string, unknown>>;

export function parseAccessibilityRequirementPatch(value: unknown, at = "$"): AccessibilityRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type CommunicationRequirementPatch = Readonly<Record<string, unknown>>;

export function parseCommunicationRequirementPatch(value: unknown, at = "$"): CommunicationRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type CostRequirementPatch = Readonly<Record<string, unknown>>;

export function parseCostRequirementPatch(value: unknown, at = "$"): CostRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type DeliveryConstraintPatch = Readonly<Record<string, unknown>>;

export function parseDeliveryConstraintPatch(value: unknown, at = "$"): DeliveryConstraintPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type EnvironmentalRequirementPatch = Readonly<Record<string, unknown>>;

export function parseEnvironmentalRequirementPatch(value: unknown, at = "$"): EnvironmentalRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type EquipmentPatch = Readonly<Record<string, unknown>>;

export function parseEquipmentPatch(value: unknown, at = "$"): EquipmentPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type FlexibilityRequirementPatch = Readonly<Record<string, unknown>>;

export function parseFlexibilityRequirementPatch(value: unknown, at = "$"): FlexibilityRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type GrowthPlanPatch = Readonly<Record<string, unknown>>;

export function parseGrowthPlanPatch(value: unknown, at = "$"): GrowthPlanPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type HumanFactorRequirementPatch = Readonly<Record<string, unknown>>;

export function parseHumanFactorRequirementPatch(value: unknown, at = "$"): HumanFactorRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type InformationRequirementPatch = Readonly<Record<string, unknown>>;

export function parseInformationRequirementPatch(value: unknown, at = "$"): InformationRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type InfrastructureRequirementPatch = Readonly<Record<string, unknown>>;

export function parseInfrastructureRequirementPatch(value: unknown, at = "$"): InfrastructureRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type OperationalRequirementPatch = Readonly<Record<string, unknown>>;

export function parseOperationalRequirementPatch(value: unknown, at = "$"): OperationalRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type OrganizationalRequirementPatch = Readonly<Record<string, unknown>>;

export function parseOrganizationalRequirementPatch(value: unknown, at = "$"): OrganizationalRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type PrivacyRequirementPatch = Readonly<Record<string, unknown>>;

export function parsePrivacyRequirementPatch(value: unknown, at = "$"): PrivacyRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export function parseProgramAccessibilityDelta(value: unknown, at = "$"): ProgramAccessibilityDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramAccessibilityRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramAccessibilityInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramAccessibilityRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramAccessibilityPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramAccessibilityInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").AccessibilityRequirement;
}

export function parseProgramAccessibilityInsertion(value: unknown, at = "$"): ProgramAccessibilityInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseAccessibilityRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramAccessibilityPatchEntry {
  readonly id: string;
  readonly patch: AccessibilityRequirementPatch;
}

export function parseProgramAccessibilityPatchEntry(value: unknown, at = "$"): ProgramAccessibilityPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseAccessibilityRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramAccessibilityRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramAccessibilityRelocation(value: unknown, at = "$"): ProgramAccessibilityRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramAccessibilityRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramAccessibilityRemoval(value: unknown, at = "$"): ProgramAccessibilityRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramCommunicationDelta(value: unknown, at = "$"): ProgramCommunicationDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramCommunicationRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramCommunicationInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramCommunicationRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramCommunicationPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramCommunicationInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").CommunicationRequirement;
}

export function parseProgramCommunicationInsertion(value: unknown, at = "$"): ProgramCommunicationInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseCommunicationRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramCommunicationPatchEntry {
  readonly id: string;
  readonly patch: CommunicationRequirementPatch;
}

export function parseProgramCommunicationPatchEntry(value: unknown, at = "$"): ProgramCommunicationPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseCommunicationRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramCommunicationRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramCommunicationRelocation(value: unknown, at = "$"): ProgramCommunicationRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramCommunicationRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramCommunicationRemoval(value: unknown, at = "$"): ProgramCommunicationRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramCostsDelta(value: unknown, at = "$"): ProgramCostsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramCostsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramCostsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramCostsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramCostsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramCostsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").CostRequirement;
}

export function parseProgramCostsInsertion(value: unknown, at = "$"): ProgramCostsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseCostRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramCostsPatchEntry {
  readonly id: string;
  readonly patch: CostRequirementPatch;
}

export function parseProgramCostsPatchEntry(value: unknown, at = "$"): ProgramCostsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseCostRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramCostsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramCostsRelocation(value: unknown, at = "$"): ProgramCostsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramCostsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramCostsRemoval(value: unknown, at = "$"): ProgramCostsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramDeliveryDelta(value: unknown, at = "$"): ProgramDeliveryDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramDeliveryRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramDeliveryInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramDeliveryRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramDeliveryPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramDeliveryInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").DeliveryConstraint;
}

export function parseProgramDeliveryInsertion(value: unknown, at = "$"): ProgramDeliveryInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseDeliveryConstraint(row["row"], `${at}.row`),
  };
}

export interface ProgramDeliveryPatchEntry {
  readonly id: string;
  readonly patch: DeliveryConstraintPatch;
}

export function parseProgramDeliveryPatchEntry(value: unknown, at = "$"): ProgramDeliveryPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseDeliveryConstraintPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramDeliveryRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramDeliveryRelocation(value: unknown, at = "$"): ProgramDeliveryRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramDeliveryRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramDeliveryRemoval(value: unknown, at = "$"): ProgramDeliveryRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramEnvironmentalDelta(value: unknown, at = "$"): ProgramEnvironmentalDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramEnvironmentalRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramEnvironmentalInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramEnvironmentalRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramEnvironmentalPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramEnvironmentalInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").EnvironmentalRequirement;
}

export function parseProgramEnvironmentalInsertion(value: unknown, at = "$"): ProgramEnvironmentalInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseEnvironmentalRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramEnvironmentalPatchEntry {
  readonly id: string;
  readonly patch: EnvironmentalRequirementPatch;
}

export function parseProgramEnvironmentalPatchEntry(value: unknown, at = "$"): ProgramEnvironmentalPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseEnvironmentalRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramEnvironmentalRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramEnvironmentalRelocation(value: unknown, at = "$"): ProgramEnvironmentalRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramEnvironmentalRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramEnvironmentalRemoval(value: unknown, at = "$"): ProgramEnvironmentalRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramEquipmentDelta(value: unknown, at = "$"): ProgramEquipmentDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramEquipmentRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramEquipmentInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramEquipmentRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramEquipmentPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramEquipmentInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Equipment;
}

export function parseProgramEquipmentInsertion(value: unknown, at = "$"): ProgramEquipmentInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseEquipment(row["row"], `${at}.row`),
  };
}

export interface ProgramEquipmentPatchEntry {
  readonly id: string;
  readonly patch: EquipmentPatch;
}

export function parseProgramEquipmentPatchEntry(value: unknown, at = "$"): ProgramEquipmentPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseEquipmentPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramEquipmentRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramEquipmentRelocation(value: unknown, at = "$"): ProgramEquipmentRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramEquipmentRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramEquipmentRemoval(value: unknown, at = "$"): ProgramEquipmentRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramFlexibilityDelta(value: unknown, at = "$"): ProgramFlexibilityDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramFlexibilityRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramFlexibilityInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramFlexibilityRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramFlexibilityPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramFlexibilityInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").FlexibilityRequirement;
}

export function parseProgramFlexibilityInsertion(value: unknown, at = "$"): ProgramFlexibilityInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseFlexibilityRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramFlexibilityPatchEntry {
  readonly id: string;
  readonly patch: FlexibilityRequirementPatch;
}

export function parseProgramFlexibilityPatchEntry(value: unknown, at = "$"): ProgramFlexibilityPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseFlexibilityRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramFlexibilityRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramFlexibilityRelocation(value: unknown, at = "$"): ProgramFlexibilityRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramFlexibilityRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramFlexibilityRemoval(value: unknown, at = "$"): ProgramFlexibilityRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramGrowthDelta(value: unknown, at = "$"): ProgramGrowthDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramGrowthRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramGrowthInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramGrowthRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramGrowthPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramGrowthInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").GrowthPlan;
}

export function parseProgramGrowthInsertion(value: unknown, at = "$"): ProgramGrowthInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseGrowthPlan(row["row"], `${at}.row`),
  };
}

export interface ProgramGrowthPatchEntry {
  readonly id: string;
  readonly patch: GrowthPlanPatch;
}

export function parseProgramGrowthPatchEntry(value: unknown, at = "$"): ProgramGrowthPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseGrowthPlanPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramGrowthRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramGrowthRelocation(value: unknown, at = "$"): ProgramGrowthRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramGrowthRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramGrowthRemoval(value: unknown, at = "$"): ProgramGrowthRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramHumanFactorsDelta(value: unknown, at = "$"): ProgramHumanFactorsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramHumanFactorsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramHumanFactorsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramHumanFactorsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramHumanFactorsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramHumanFactorsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").HumanFactorRequirement;
}

export function parseProgramHumanFactorsInsertion(value: unknown, at = "$"): ProgramHumanFactorsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseHumanFactorRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramHumanFactorsPatchEntry {
  readonly id: string;
  readonly patch: HumanFactorRequirementPatch;
}

export function parseProgramHumanFactorsPatchEntry(value: unknown, at = "$"): ProgramHumanFactorsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseHumanFactorRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramHumanFactorsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramHumanFactorsRelocation(value: unknown, at = "$"): ProgramHumanFactorsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramHumanFactorsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramHumanFactorsRemoval(value: unknown, at = "$"): ProgramHumanFactorsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramInformationDelta(value: unknown, at = "$"): ProgramInformationDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramInformationRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramInformationInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramInformationRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramInformationPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramInformationInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").InformationRequirement;
}

export function parseProgramInformationInsertion(value: unknown, at = "$"): ProgramInformationInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseInformationRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramInformationPatchEntry {
  readonly id: string;
  readonly patch: InformationRequirementPatch;
}

export function parseProgramInformationPatchEntry(value: unknown, at = "$"): ProgramInformationPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseInformationRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramInformationRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramInformationRelocation(value: unknown, at = "$"): ProgramInformationRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramInformationRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramInformationRemoval(value: unknown, at = "$"): ProgramInformationRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramInfrastructureDelta(value: unknown, at = "$"): ProgramInfrastructureDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramInfrastructureRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramInfrastructureInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramInfrastructureRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramInfrastructurePatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramInfrastructureInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").InfrastructureRequirement;
}

export function parseProgramInfrastructureInsertion(value: unknown, at = "$"): ProgramInfrastructureInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseInfrastructureRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramInfrastructurePatchEntry {
  readonly id: string;
  readonly patch: InfrastructureRequirementPatch;
}

export function parseProgramInfrastructurePatchEntry(value: unknown, at = "$"): ProgramInfrastructurePatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseInfrastructureRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramInfrastructureRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramInfrastructureRelocation(value: unknown, at = "$"): ProgramInfrastructureRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramInfrastructureRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramInfrastructureRemoval(value: unknown, at = "$"): ProgramInfrastructureRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramOperationsDelta(value: unknown, at = "$"): ProgramOperationsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramOperationsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramOperationsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramOperationsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramOperationsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramOperationsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").OperationalRequirement;
}

export function parseProgramOperationsInsertion(value: unknown, at = "$"): ProgramOperationsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseOperationalRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramOperationsPatchEntry {
  readonly id: string;
  readonly patch: OperationalRequirementPatch;
}

export function parseProgramOperationsPatchEntry(value: unknown, at = "$"): ProgramOperationsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseOperationalRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramOperationsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramOperationsRelocation(value: unknown, at = "$"): ProgramOperationsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramOperationsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramOperationsRemoval(value: unknown, at = "$"): ProgramOperationsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramOrganizationalDelta(value: unknown, at = "$"): ProgramOrganizationalDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramOrganizationalRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramOrganizationalInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramOrganizationalRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramOrganizationalPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramOrganizationalInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").OrganizationalRequirement;
}

export function parseProgramOrganizationalInsertion(value: unknown, at = "$"): ProgramOrganizationalInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseOrganizationalRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramOrganizationalPatchEntry {
  readonly id: string;
  readonly patch: OrganizationalRequirementPatch;
}

export function parseProgramOrganizationalPatchEntry(value: unknown, at = "$"): ProgramOrganizationalPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseOrganizationalRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramOrganizationalRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramOrganizationalRelocation(value: unknown, at = "$"): ProgramOrganizationalRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramOrganizationalRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramOrganizationalRemoval(value: unknown, at = "$"): ProgramOrganizationalRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramPrivacyDelta(value: unknown, at = "$"): ProgramPrivacyDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramPrivacyRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramPrivacyInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramPrivacyRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramPrivacyPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramPrivacyInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").PrivacyRequirement;
}

export function parseProgramPrivacyInsertion(value: unknown, at = "$"): ProgramPrivacyInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parsePrivacyRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramPrivacyPatchEntry {
  readonly id: string;
  readonly patch: PrivacyRequirementPatch;
}

export function parseProgramPrivacyPatchEntry(value: unknown, at = "$"): ProgramPrivacyPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parsePrivacyRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramPrivacyRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramPrivacyRelocation(value: unknown, at = "$"): ProgramPrivacyRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramPrivacyRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramPrivacyRemoval(value: unknown, at = "$"): ProgramPrivacyRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramRegulatoryDelta(value: unknown, at = "$"): ProgramRegulatoryDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramRegulatoryRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramRegulatoryInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramRegulatoryRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramRegulatoryPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramRegulatoryInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").RegulatoryRequirement;
}

export function parseProgramRegulatoryInsertion(value: unknown, at = "$"): ProgramRegulatoryInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseRegulatoryRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramRegulatoryPatchEntry {
  readonly id: string;
  readonly patch: RegulatoryRequirementPatch;
}

export function parseProgramRegulatoryPatchEntry(value: unknown, at = "$"): ProgramRegulatoryPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseRegulatoryRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramRegulatoryRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramRegulatoryRelocation(value: unknown, at = "$"): ProgramRegulatoryRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramRegulatoryRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramRegulatoryRemoval(value: unknown, at = "$"): ProgramRegulatoryRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramResilienceDelta(value: unknown, at = "$"): ProgramResilienceDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramResilienceRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramResilienceInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramResilienceRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramResiliencePatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramResilienceInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").ResilienceRequirement;
}

export function parseProgramResilienceInsertion(value: unknown, at = "$"): ProgramResilienceInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseResilienceRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramResiliencePatchEntry {
  readonly id: string;
  readonly patch: ResilienceRequirementPatch;
}

export function parseProgramResiliencePatchEntry(value: unknown, at = "$"): ProgramResiliencePatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseResilienceRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramResilienceRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramResilienceRelocation(value: unknown, at = "$"): ProgramResilienceRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramResilienceRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramResilienceRemoval(value: unknown, at = "$"): ProgramResilienceRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramResourcesDelta(value: unknown, at = "$"): ProgramResourcesDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramResourcesRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramResourcesInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramResourcesRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramResourcesPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramResourcesInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Resource;
}

export function parseProgramResourcesInsertion(value: unknown, at = "$"): ProgramResourcesInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseResource(row["row"], `${at}.row`),
  };
}

export interface ProgramResourcesPatchEntry {
  readonly id: string;
  readonly patch: ResourcePatch;
}

export function parseProgramResourcesPatchEntry(value: unknown, at = "$"): ProgramResourcesPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseResourcePatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramResourcesRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramResourcesRelocation(value: unknown, at = "$"): ProgramResourcesRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramResourcesRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramResourcesRemoval(value: unknown, at = "$"): ProgramResourcesRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramSafetyDelta(value: unknown, at = "$"): ProgramSafetyDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramSafetyRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramSafetyInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramSafetyRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramSafetyPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramSafetyInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").SafetyRequirement;
}

export function parseProgramSafetyInsertion(value: unknown, at = "$"): ProgramSafetyInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseSafetyRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramSafetyPatchEntry {
  readonly id: string;
  readonly patch: SafetyRequirementPatch;
}

export function parseProgramSafetyPatchEntry(value: unknown, at = "$"): ProgramSafetyPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseSafetyRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramSafetyRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramSafetyRelocation(value: unknown, at = "$"): ProgramSafetyRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramSafetyRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramSafetyRemoval(value: unknown, at = "$"): ProgramSafetyRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramSchedulesDelta(value: unknown, at = "$"): ProgramSchedulesDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramSchedulesRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramSchedulesInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramSchedulesRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramSchedulesPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramSchedulesInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").ScheduleRequirement;
}

export function parseProgramSchedulesInsertion(value: unknown, at = "$"): ProgramSchedulesInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseScheduleRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramSchedulesPatchEntry {
  readonly id: string;
  readonly patch: ScheduleRequirementPatch;
}

export function parseProgramSchedulesPatchEntry(value: unknown, at = "$"): ProgramSchedulesPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseScheduleRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramSchedulesRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramSchedulesRelocation(value: unknown, at = "$"): ProgramSchedulesRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramSchedulesRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramSchedulesRemoval(value: unknown, at = "$"): ProgramSchedulesRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramSecurityDelta(value: unknown, at = "$"): ProgramSecurityDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramSecurityRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramSecurityInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramSecurityRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramSecurityPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramSecurityInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").SecurityRequirement;
}

export function parseProgramSecurityInsertion(value: unknown, at = "$"): ProgramSecurityInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseSecurityRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramSecurityPatchEntry {
  readonly id: string;
  readonly patch: SecurityRequirementPatch;
}

export function parseProgramSecurityPatchEntry(value: unknown, at = "$"): ProgramSecurityPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseSecurityRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramSecurityRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramSecurityRelocation(value: unknown, at = "$"): ProgramSecurityRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramSecurityRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramSecurityRemoval(value: unknown, at = "$"): ProgramSecurityRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramServicesDelta(value: unknown, at = "$"): ProgramServicesDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramServicesRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramServicesInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramServicesRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramServicesPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramServicesInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").ServiceRequirement;
}

export function parseProgramServicesInsertion(value: unknown, at = "$"): ProgramServicesInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseServiceRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramServicesPatchEntry {
  readonly id: string;
  readonly patch: ServiceRequirementPatch;
}

export function parseProgramServicesPatchEntry(value: unknown, at = "$"): ProgramServicesPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseServiceRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramServicesRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramServicesRelocation(value: unknown, at = "$"): ProgramServicesRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramServicesRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramServicesRemoval(value: unknown, at = "$"): ProgramServicesRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramSiteContextDelta(value: unknown, at = "$"): ProgramSiteContextDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramSiteContextRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramSiteContextInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramSiteContextRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramSiteContextPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramSiteContextInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").SiteContext;
}

export function parseProgramSiteContextInsertion(value: unknown, at = "$"): ProgramSiteContextInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseSiteContext(row["row"], `${at}.row`),
  };
}

export interface ProgramSiteContextPatchEntry {
  readonly id: string;
  readonly patch: SiteContextPatch;
}

export function parseProgramSiteContextPatchEntry(value: unknown, at = "$"): ProgramSiteContextPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseSiteContextPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramSiteContextRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramSiteContextRelocation(value: unknown, at = "$"): ProgramSiteContextRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramSiteContextRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramSiteContextRemoval(value: unknown, at = "$"): ProgramSiteContextRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramStorageDelta(value: unknown, at = "$"): ProgramStorageDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramStorageRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramStorageInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramStorageRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramStoragePatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramStorageInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").StorageRequirement;
}

export function parseProgramStorageInsertion(value: unknown, at = "$"): ProgramStorageInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseStorageRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramStoragePatchEntry {
  readonly id: string;
  readonly patch: StorageRequirementPatch;
}

export function parseProgramStoragePatchEntry(value: unknown, at = "$"): ProgramStoragePatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseStorageRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramStorageRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramStorageRelocation(value: unknown, at = "$"): ProgramStorageRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramStorageRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramStorageRemoval(value: unknown, at = "$"): ProgramStorageRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramSustainabilityDelta(value: unknown, at = "$"): ProgramSustainabilityDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramSustainabilityRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramSustainabilityInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramSustainabilityRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramSustainabilityPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramSustainabilityInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").SustainabilityRequirement;
}

export function parseProgramSustainabilityInsertion(value: unknown, at = "$"): ProgramSustainabilityInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseSustainabilityRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramSustainabilityPatchEntry {
  readonly id: string;
  readonly patch: SustainabilityRequirementPatch;
}

export function parseProgramSustainabilityPatchEntry(value: unknown, at = "$"): ProgramSustainabilityPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseSustainabilityRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramSustainabilityRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramSustainabilityRelocation(value: unknown, at = "$"): ProgramSustainabilityRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramSustainabilityRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramSustainabilityRemoval(value: unknown, at = "$"): ProgramSustainabilityRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramWayfindingDelta(value: unknown, at = "$"): ProgramWayfindingDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramWayfindingRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramWayfindingInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramWayfindingRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramWayfindingPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramWayfindingInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").WayfindingRequirement;
}

export function parseProgramWayfindingInsertion(value: unknown, at = "$"): ProgramWayfindingInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseWayfindingRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramWayfindingPatchEntry {
  readonly id: string;
  readonly patch: WayfindingRequirementPatch;
}

export function parseProgramWayfindingPatchEntry(value: unknown, at = "$"): ProgramWayfindingPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseWayfindingRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramWayfindingRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramWayfindingRelocation(value: unknown, at = "$"): ProgramWayfindingRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramWayfindingRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramWayfindingRemoval(value: unknown, at = "$"): ProgramWayfindingRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export type RegulatoryRequirementPatch = Readonly<Record<string, unknown>>;

export function parseRegulatoryRequirementPatch(value: unknown, at = "$"): RegulatoryRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type ResilienceRequirementPatch = Readonly<Record<string, unknown>>;

export function parseResilienceRequirementPatch(value: unknown, at = "$"): ResilienceRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type ResourcePatch = Readonly<Record<string, unknown>>;

export function parseResourcePatch(value: unknown, at = "$"): ResourcePatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type SafetyRequirementPatch = Readonly<Record<string, unknown>>;

export function parseSafetyRequirementPatch(value: unknown, at = "$"): SafetyRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type ScheduleRequirementPatch = Readonly<Record<string, unknown>>;

export function parseScheduleRequirementPatch(value: unknown, at = "$"): ScheduleRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type SecurityRequirementPatch = Readonly<Record<string, unknown>>;

export function parseSecurityRequirementPatch(value: unknown, at = "$"): SecurityRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type ServiceRequirementPatch = Readonly<Record<string, unknown>>;

export function parseServiceRequirementPatch(value: unknown, at = "$"): ServiceRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type SiteContextPatch = Readonly<Record<string, unknown>>;

export function parseSiteContextPatch(value: unknown, at = "$"): SiteContextPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type StorageRequirementPatch = Readonly<Record<string, unknown>>;

export function parseStorageRequirementPatch(value: unknown, at = "$"): StorageRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type SustainabilityRequirementPatch = Readonly<Record<string, unknown>>;

export function parseSustainabilityRequirementPatch(value: unknown, at = "$"): SustainabilityRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type WayfindingRequirementPatch = Readonly<Record<string, unknown>>;

export function parseWayfindingRequirementPatch(value: unknown, at = "$"): WayfindingRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}
