/** 📐️ Program snapshot: the parsers of the requirement registers (accessibility to wayfinding). */
import { architectProgramSnapshotGuardArray, architectProgramSnapshotGuardBoolean, architectProgramSnapshotGuardClosed, architectProgramSnapshotGuardInteger, architectProgramSnapshotGuardObject, architectProgramSnapshotGuardString } from "../🛡️guard/🟦️.ts";
import { parseAccessLevel, parseBinary64Transport, parseCostBasis, parseDeliveryPhase, parseEnvironmentalParameter, parseHumanFactorAspect, parseLifecycleStatus, parseOwnership, parsePriority, parsePrivacyKind, parseQuantitySpec, parseRiskLevel, parseSafetyDomain, parseSecurityControlKind, parseStorageClass, parseTaggedNote, parseTextField, parseTimestampMeta, parseValidationStatus } from "../🧩️entities-shared/🟦️.ts";
import type { AccessLevel, Binary64Transport, CostBasis, DeliveryPhase, EnvironmentalParameter, HumanFactorAspect, LifecycleStatus, Ownership, Priority, PrivacyKind, QuantitySpec, RiskLevel, SafetyDomain, SecurityControlKind, StorageClass, TaggedNote, TextField, TimestampMeta, ValidationStatus } from "../🧩️entities-shared/🟦️.ts";

export interface AccessibilityRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly standard: string;
  readonly level: string | null;
  readonly userProfileIds: readonly string[];
  readonly elementIds: readonly string[];
  readonly routeIds: readonly string[];
  readonly clearWidthM: Binary64Transport | null;
  readonly clearHeightM: Binary64Transport | null;
  readonly turningCircleM: Binary64Transport | null;
  readonly rampSlope: Binary64Transport | null;
  readonly liftRequired: boolean;
  readonly tactileGuidance: boolean;
  readonly hearingLoop: boolean;
  readonly visualContrast: boolean;
  readonly signageRequirements: readonly string[];
  readonly controlsHeight: string | null;
  readonly emergencyEvacuation: readonly string[];
  readonly serviceAnimalPolicy: string | null;
  readonly companionSeating: boolean;
  readonly verificationPlan: string | null;
  readonly exceptions: readonly string[];
  readonly wcagConformance: string | null;
  readonly universalDesignPrinciples: readonly string[];
}

export function parseAccessibilityRequirement(value: unknown, at = "$"): AccessibilityRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "standard", "level", "userProfileIds", "elementIds", "routeIds", "clearWidthM", "clearHeightM", "turningCircleM", "rampSlope", "liftRequired", "tactileGuidance", "hearingLoop", "visualContrast", "signageRequirements", "controlsHeight", "emergencyEvacuation", "serviceAnimalPolicy", "companionSeating", "verificationPlan", "exceptions", "wcagConformance", "universalDesignPrinciples"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    standard: architectProgramSnapshotGuardString(row["standard"], `${at}.standard`),
    level: (row["level"] === null ? null : architectProgramSnapshotGuardString(row["level"], `${at}.level`)),
    userProfileIds: architectProgramSnapshotGuardArray(row["userProfileIds"], `${at}.userProfileIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.userProfileIds[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    routeIds: architectProgramSnapshotGuardArray(row["routeIds"], `${at}.routeIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.routeIds[${index}]`)),
    clearWidthM: (row["clearWidthM"] === null ? null : parseBinary64Transport(row["clearWidthM"], `${at}.clearWidthM`)),
    clearHeightM: (row["clearHeightM"] === null ? null : parseBinary64Transport(row["clearHeightM"], `${at}.clearHeightM`)),
    turningCircleM: (row["turningCircleM"] === null ? null : parseBinary64Transport(row["turningCircleM"], `${at}.turningCircleM`)),
    rampSlope: (row["rampSlope"] === null ? null : parseBinary64Transport(row["rampSlope"], `${at}.rampSlope`)),
    liftRequired: architectProgramSnapshotGuardBoolean(row["liftRequired"], `${at}.liftRequired`),
    tactileGuidance: architectProgramSnapshotGuardBoolean(row["tactileGuidance"], `${at}.tactileGuidance`),
    hearingLoop: architectProgramSnapshotGuardBoolean(row["hearingLoop"], `${at}.hearingLoop`),
    visualContrast: architectProgramSnapshotGuardBoolean(row["visualContrast"], `${at}.visualContrast`),
    signageRequirements: architectProgramSnapshotGuardArray(row["signageRequirements"], `${at}.signageRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.signageRequirements[${index}]`)),
    controlsHeight: (row["controlsHeight"] === null ? null : architectProgramSnapshotGuardString(row["controlsHeight"], `${at}.controlsHeight`)),
    emergencyEvacuation: architectProgramSnapshotGuardArray(row["emergencyEvacuation"], `${at}.emergencyEvacuation`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.emergencyEvacuation[${index}]`)),
    serviceAnimalPolicy: (row["serviceAnimalPolicy"] === null ? null : architectProgramSnapshotGuardString(row["serviceAnimalPolicy"], `${at}.serviceAnimalPolicy`)),
    companionSeating: architectProgramSnapshotGuardBoolean(row["companionSeating"], `${at}.companionSeating`),
    verificationPlan: (row["verificationPlan"] === null ? null : architectProgramSnapshotGuardString(row["verificationPlan"], `${at}.verificationPlan`)),
    exceptions: architectProgramSnapshotGuardArray(row["exceptions"], `${at}.exceptions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.exceptions[${index}]`)),
    wcagConformance: (row["wcagConformance"] === null ? null : architectProgramSnapshotGuardString(row["wcagConformance"], `${at}.wcagConformance`)),
    universalDesignPrinciples: architectProgramSnapshotGuardArray(row["universalDesignPrinciples"], `${at}.universalDesignPrinciples`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.universalDesignPrinciples[${index}]`)),
  };
}

export interface CommunicationRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly channel: string;
  readonly audienceIds: readonly string[];
  readonly messageTypes: readonly string[];
  readonly frequency: string | null;
  readonly medium: readonly string[];
  readonly language: readonly string[];
  readonly accessibility: readonly string[];
  readonly emergencyUse: boolean;
  readonly twoWay: boolean;
  readonly recordingPolicy: string | null;
  readonly signageLocations: readonly string[];
  readonly technology: readonly string[];
  readonly escalationPath: readonly string[];
  readonly feedbackLoop: boolean;
  readonly privacyControls: readonly string[];
  readonly elementIds: readonly string[];
  readonly standards: readonly string[];
  readonly ownerId: string | null;
  readonly templates: readonly string[];
}

export function parseCommunicationRequirement(value: unknown, at = "$"): CommunicationRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "channel", "audienceIds", "messageTypes", "frequency", "medium", "language", "accessibility", "emergencyUse", "twoWay", "recordingPolicy", "signageLocations", "technology", "escalationPath", "feedbackLoop", "privacyControls", "elementIds", "standards", "ownerId", "templates"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    channel: architectProgramSnapshotGuardString(row["channel"], `${at}.channel`),
    audienceIds: architectProgramSnapshotGuardArray(row["audienceIds"], `${at}.audienceIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.audienceIds[${index}]`)),
    messageTypes: architectProgramSnapshotGuardArray(row["messageTypes"], `${at}.messageTypes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.messageTypes[${index}]`)),
    frequency: (row["frequency"] === null ? null : architectProgramSnapshotGuardString(row["frequency"], `${at}.frequency`)),
    medium: architectProgramSnapshotGuardArray(row["medium"], `${at}.medium`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.medium[${index}]`)),
    language: architectProgramSnapshotGuardArray(row["language"], `${at}.language`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.language[${index}]`)),
    accessibility: architectProgramSnapshotGuardArray(row["accessibility"], `${at}.accessibility`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.accessibility[${index}]`)),
    emergencyUse: architectProgramSnapshotGuardBoolean(row["emergencyUse"], `${at}.emergencyUse`),
    twoWay: architectProgramSnapshotGuardBoolean(row["twoWay"], `${at}.twoWay`),
    recordingPolicy: (row["recordingPolicy"] === null ? null : architectProgramSnapshotGuardString(row["recordingPolicy"], `${at}.recordingPolicy`)),
    signageLocations: architectProgramSnapshotGuardArray(row["signageLocations"], `${at}.signageLocations`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.signageLocations[${index}]`)),
    technology: architectProgramSnapshotGuardArray(row["technology"], `${at}.technology`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.technology[${index}]`)),
    escalationPath: architectProgramSnapshotGuardArray(row["escalationPath"], `${at}.escalationPath`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.escalationPath[${index}]`)),
    feedbackLoop: architectProgramSnapshotGuardBoolean(row["feedbackLoop"], `${at}.feedbackLoop`),
    privacyControls: architectProgramSnapshotGuardArray(row["privacyControls"], `${at}.privacyControls`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.privacyControls[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    standards: architectProgramSnapshotGuardArray(row["standards"], `${at}.standards`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.standards[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    templates: architectProgramSnapshotGuardArray(row["templates"], `${at}.templates`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.templates[${index}]`)),
  };
}

export interface CostRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly costItem: string;
  readonly basis: CostBasis;
  readonly amount: Binary64Transport | null;
  readonly currency: string;
  readonly quantityBasis: string | null;
  readonly unitCost: Binary64Transport | null;
  readonly contingencyPercent: Binary64Transport | null;
  readonly escalationRate: Binary64Transport | null;
  readonly fundingSource: string | null;
  readonly elementIds: readonly string[];
  readonly requirementIds: readonly string[];
  readonly phase: DeliveryPhase | null;
  readonly cashFlowProfile: readonly string[];
  readonly valueEngineeringNotes: readonly string[];
  readonly benchmarkRef: string | null;
  readonly approvalStatus: ValidationStatus;
  readonly ownerId: string | null;
  readonly assumptions: readonly string[];
  readonly sensitivityFactors: readonly string[];
}

export function parseCostRequirement(value: unknown, at = "$"): CostRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "costItem", "basis", "amount", "currency", "quantityBasis", "unitCost", "contingencyPercent", "escalationRate", "fundingSource", "elementIds", "requirementIds", "phase", "cashFlowProfile", "valueEngineeringNotes", "benchmarkRef", "approvalStatus", "ownerId", "assumptions", "sensitivityFactors"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    costItem: architectProgramSnapshotGuardString(row["costItem"], `${at}.costItem`),
    basis: parseCostBasis(row["basis"], `${at}.basis`),
    amount: (row["amount"] === null ? null : parseBinary64Transport(row["amount"], `${at}.amount`)),
    currency: architectProgramSnapshotGuardString(row["currency"], `${at}.currency`),
    quantityBasis: (row["quantityBasis"] === null ? null : architectProgramSnapshotGuardString(row["quantityBasis"], `${at}.quantityBasis`)),
    unitCost: (row["unitCost"] === null ? null : parseBinary64Transport(row["unitCost"], `${at}.unitCost`)),
    contingencyPercent: (row["contingencyPercent"] === null ? null : parseBinary64Transport(row["contingencyPercent"], `${at}.contingencyPercent`)),
    escalationRate: (row["escalationRate"] === null ? null : parseBinary64Transport(row["escalationRate"], `${at}.escalationRate`)),
    fundingSource: (row["fundingSource"] === null ? null : architectProgramSnapshotGuardString(row["fundingSource"], `${at}.fundingSource`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    requirementIds: architectProgramSnapshotGuardArray(row["requirementIds"], `${at}.requirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.requirementIds[${index}]`)),
    phase: (row["phase"] === null ? null : parseDeliveryPhase(row["phase"], `${at}.phase`)),
    cashFlowProfile: architectProgramSnapshotGuardArray(row["cashFlowProfile"], `${at}.cashFlowProfile`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.cashFlowProfile[${index}]`)),
    valueEngineeringNotes: architectProgramSnapshotGuardArray(row["valueEngineeringNotes"], `${at}.valueEngineeringNotes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.valueEngineeringNotes[${index}]`)),
    benchmarkRef: (row["benchmarkRef"] === null ? null : architectProgramSnapshotGuardString(row["benchmarkRef"], `${at}.benchmarkRef`)),
    approvalStatus: parseValidationStatus(row["approvalStatus"], `${at}.approvalStatus`),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    assumptions: architectProgramSnapshotGuardArray(row["assumptions"], `${at}.assumptions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.assumptions[${index}]`)),
    sensitivityFactors: architectProgramSnapshotGuardArray(row["sensitivityFactors"], `${at}.sensitivityFactors`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.sensitivityFactors[${index}]`)),
  };
}

export interface DeliveryConstraint {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly constraintType: string;
  readonly constraintDetails: TextField;
  readonly phase: DeliveryPhase;
  readonly hardDeadline: string | null;
  readonly softDeadline: string | null;
  readonly impactedElementIds: readonly string[];
  readonly impactedRequirementIds: readonly string[];
  readonly workHours: string | null;
  readonly noiseRestrictions: readonly string[];
  readonly accessRestrictions: readonly string[];
  readonly siteLogistics: readonly string[];
  readonly procurementLeadTime: string | null;
  readonly approvalGates: readonly string[];
  readonly occupancyConstraints: readonly string[];
  readonly weatherWindows: readonly string[];
  readonly penaltyClauses: readonly string[];
  readonly mitigationOptions: readonly string[];
  readonly ownerId: string | null;
  readonly riskIds: readonly string[];
  readonly constraintStatus: LifecycleStatus;
}

export function parseDeliveryConstraint(value: unknown, at = "$"): DeliveryConstraint {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "constraintType", "constraintDetails", "phase", "hardDeadline", "softDeadline", "impactedElementIds", "impactedRequirementIds", "workHours", "noiseRestrictions", "accessRestrictions", "siteLogistics", "procurementLeadTime", "approvalGates", "occupancyConstraints", "weatherWindows", "penaltyClauses", "mitigationOptions", "ownerId", "riskIds", "constraintStatus"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    constraintType: architectProgramSnapshotGuardString(row["constraintType"], `${at}.constraintType`),
    constraintDetails: parseTextField(row["constraintDetails"], `${at}.constraintDetails`),
    phase: parseDeliveryPhase(row["phase"], `${at}.phase`),
    hardDeadline: (row["hardDeadline"] === null ? null : architectProgramSnapshotGuardString(row["hardDeadline"], `${at}.hardDeadline`)),
    softDeadline: (row["softDeadline"] === null ? null : architectProgramSnapshotGuardString(row["softDeadline"], `${at}.softDeadline`)),
    impactedElementIds: architectProgramSnapshotGuardArray(row["impactedElementIds"], `${at}.impactedElementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.impactedElementIds[${index}]`)),
    impactedRequirementIds: architectProgramSnapshotGuardArray(row["impactedRequirementIds"], `${at}.impactedRequirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.impactedRequirementIds[${index}]`)),
    workHours: (row["workHours"] === null ? null : architectProgramSnapshotGuardString(row["workHours"], `${at}.workHours`)),
    noiseRestrictions: architectProgramSnapshotGuardArray(row["noiseRestrictions"], `${at}.noiseRestrictions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.noiseRestrictions[${index}]`)),
    accessRestrictions: architectProgramSnapshotGuardArray(row["accessRestrictions"], `${at}.accessRestrictions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.accessRestrictions[${index}]`)),
    siteLogistics: architectProgramSnapshotGuardArray(row["siteLogistics"], `${at}.siteLogistics`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.siteLogistics[${index}]`)),
    procurementLeadTime: (row["procurementLeadTime"] === null ? null : architectProgramSnapshotGuardString(row["procurementLeadTime"], `${at}.procurementLeadTime`)),
    approvalGates: architectProgramSnapshotGuardArray(row["approvalGates"], `${at}.approvalGates`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.approvalGates[${index}]`)),
    occupancyConstraints: architectProgramSnapshotGuardArray(row["occupancyConstraints"], `${at}.occupancyConstraints`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.occupancyConstraints[${index}]`)),
    weatherWindows: architectProgramSnapshotGuardArray(row["weatherWindows"], `${at}.weatherWindows`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.weatherWindows[${index}]`)),
    penaltyClauses: architectProgramSnapshotGuardArray(row["penaltyClauses"], `${at}.penaltyClauses`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.penaltyClauses[${index}]`)),
    mitigationOptions: architectProgramSnapshotGuardArray(row["mitigationOptions"], `${at}.mitigationOptions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.mitigationOptions[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    riskIds: architectProgramSnapshotGuardArray(row["riskIds"], `${at}.riskIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.riskIds[${index}]`)),
    constraintStatus: parseLifecycleStatus(row["constraintStatus"], `${at}.constraintStatus`),
  };
}

export interface EnvironmentalRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly parameterKind: EnvironmentalParameter;
  readonly parameter: string;
  readonly targetValue: Binary64Transport | null;
  readonly unit: string | null;
  readonly minValue: Binary64Transport | null;
  readonly maxValue: Binary64Transport | null;
  readonly comfortBand: string | null;
  readonly measurementMethod: string | null;
  readonly monitoringFrequency: string | null;
  readonly elementIds: readonly string[];
  readonly occupancyBasis: string | null;
  readonly seasonalVariation: readonly string[];
  readonly energyImplications: readonly string[];
  readonly standards: readonly string[];
  readonly certificationTargets: readonly string[];
  readonly outdoorConditions: readonly string[];
  readonly ventilationStrategy: string | null;
  readonly daylightTarget: string | null;
  readonly acousticTarget: string | null;
  readonly iaqTarget: string | null;
  readonly verificationPlan: string | null;
}

export function parseEnvironmentalRequirement(value: unknown, at = "$"): EnvironmentalRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "parameterKind", "parameter", "targetValue", "unit", "minValue", "maxValue", "comfortBand", "measurementMethod", "monitoringFrequency", "elementIds", "occupancyBasis", "seasonalVariation", "energyImplications", "standards", "certificationTargets", "outdoorConditions", "ventilationStrategy", "daylightTarget", "acousticTarget", "iaqTarget", "verificationPlan"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    parameterKind: parseEnvironmentalParameter(row["parameterKind"], `${at}.parameterKind`),
    parameter: architectProgramSnapshotGuardString(row["parameter"], `${at}.parameter`),
    targetValue: (row["targetValue"] === null ? null : parseBinary64Transport(row["targetValue"], `${at}.targetValue`)),
    unit: (row["unit"] === null ? null : architectProgramSnapshotGuardString(row["unit"], `${at}.unit`)),
    minValue: (row["minValue"] === null ? null : parseBinary64Transport(row["minValue"], `${at}.minValue`)),
    maxValue: (row["maxValue"] === null ? null : parseBinary64Transport(row["maxValue"], `${at}.maxValue`)),
    comfortBand: (row["comfortBand"] === null ? null : architectProgramSnapshotGuardString(row["comfortBand"], `${at}.comfortBand`)),
    measurementMethod: (row["measurementMethod"] === null ? null : architectProgramSnapshotGuardString(row["measurementMethod"], `${at}.measurementMethod`)),
    monitoringFrequency: (row["monitoringFrequency"] === null ? null : architectProgramSnapshotGuardString(row["monitoringFrequency"], `${at}.monitoringFrequency`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    occupancyBasis: (row["occupancyBasis"] === null ? null : architectProgramSnapshotGuardString(row["occupancyBasis"], `${at}.occupancyBasis`)),
    seasonalVariation: architectProgramSnapshotGuardArray(row["seasonalVariation"], `${at}.seasonalVariation`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.seasonalVariation[${index}]`)),
    energyImplications: architectProgramSnapshotGuardArray(row["energyImplications"], `${at}.energyImplications`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.energyImplications[${index}]`)),
    standards: architectProgramSnapshotGuardArray(row["standards"], `${at}.standards`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.standards[${index}]`)),
    certificationTargets: architectProgramSnapshotGuardArray(row["certificationTargets"], `${at}.certificationTargets`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.certificationTargets[${index}]`)),
    outdoorConditions: architectProgramSnapshotGuardArray(row["outdoorConditions"], `${at}.outdoorConditions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.outdoorConditions[${index}]`)),
    ventilationStrategy: (row["ventilationStrategy"] === null ? null : architectProgramSnapshotGuardString(row["ventilationStrategy"], `${at}.ventilationStrategy`)),
    daylightTarget: (row["daylightTarget"] === null ? null : architectProgramSnapshotGuardString(row["daylightTarget"], `${at}.daylightTarget`)),
    acousticTarget: (row["acousticTarget"] === null ? null : architectProgramSnapshotGuardString(row["acousticTarget"], `${at}.acousticTarget`)),
    iaqTarget: (row["iaqTarget"] === null ? null : architectProgramSnapshotGuardString(row["iaqTarget"], `${at}.iaqTarget`)),
    verificationPlan: (row["verificationPlan"] === null ? null : architectProgramSnapshotGuardString(row["verificationPlan"], `${at}.verificationPlan`)),
  };
}

export interface Equipment {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly code: string;
  readonly category: string;
  readonly manufacturer: string | null;
  readonly model: string | null;
  readonly quantity: QuantitySpec;
  readonly dimensions: string | null;
  readonly weightKg: Binary64Transport | null;
  readonly powerKw: Binary64Transport | null;
  readonly utilityConnections: readonly string[];
  readonly ventilation: string | null;
  readonly noiseLevelDb: Binary64Transport | null;
  readonly clearance: string | null;
  readonly mounting: string | null;
  readonly elementIds: readonly string[];
  readonly activityIds: readonly string[];
  readonly maintenanceAccess: readonly string[];
  readonly lifecycleYears: number | null;
  readonly replacementCost: Binary64Transport | null;
  readonly standards: readonly string[];
  readonly supplier: string | null;
  readonly activityLinkIds: readonly string[];
  readonly installationRequirements: readonly string[];
  readonly commissioningNotes: readonly string[];
  readonly spareParts: readonly string[];
}

export function parseEquipment(value: unknown, at = "$"): Equipment {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "code", "category", "manufacturer", "model", "quantity", "dimensions", "weightKg", "powerKw", "utilityConnections", "ventilation", "noiseLevelDb", "clearance", "mounting", "elementIds", "activityIds", "maintenanceAccess", "lifecycleYears", "replacementCost", "standards", "supplier", "activityLinkIds", "installationRequirements", "commissioningNotes", "spareParts"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    code: architectProgramSnapshotGuardString(row["code"], `${at}.code`),
    category: architectProgramSnapshotGuardString(row["category"], `${at}.category`),
    manufacturer: (row["manufacturer"] === null ? null : architectProgramSnapshotGuardString(row["manufacturer"], `${at}.manufacturer`)),
    model: (row["model"] === null ? null : architectProgramSnapshotGuardString(row["model"], `${at}.model`)),
    quantity: parseQuantitySpec(row["quantity"], `${at}.quantity`),
    dimensions: (row["dimensions"] === null ? null : architectProgramSnapshotGuardString(row["dimensions"], `${at}.dimensions`)),
    weightKg: (row["weightKg"] === null ? null : parseBinary64Transport(row["weightKg"], `${at}.weightKg`)),
    powerKw: (row["powerKw"] === null ? null : parseBinary64Transport(row["powerKw"], `${at}.powerKw`)),
    utilityConnections: architectProgramSnapshotGuardArray(row["utilityConnections"], `${at}.utilityConnections`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.utilityConnections[${index}]`)),
    ventilation: (row["ventilation"] === null ? null : architectProgramSnapshotGuardString(row["ventilation"], `${at}.ventilation`)),
    noiseLevelDb: (row["noiseLevelDb"] === null ? null : parseBinary64Transport(row["noiseLevelDb"], `${at}.noiseLevelDb`)),
    clearance: (row["clearance"] === null ? null : architectProgramSnapshotGuardString(row["clearance"], `${at}.clearance`)),
    mounting: (row["mounting"] === null ? null : architectProgramSnapshotGuardString(row["mounting"], `${at}.mounting`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    activityIds: architectProgramSnapshotGuardArray(row["activityIds"], `${at}.activityIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.activityIds[${index}]`)),
    maintenanceAccess: architectProgramSnapshotGuardArray(row["maintenanceAccess"], `${at}.maintenanceAccess`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.maintenanceAccess[${index}]`)),
    lifecycleYears: (row["lifecycleYears"] === null ? null : architectProgramSnapshotGuardInteger(row["lifecycleYears"], `${at}.lifecycleYears`, {"minimum": 0, "maximum": 4294967295})),
    replacementCost: (row["replacementCost"] === null ? null : parseBinary64Transport(row["replacementCost"], `${at}.replacementCost`)),
    standards: architectProgramSnapshotGuardArray(row["standards"], `${at}.standards`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.standards[${index}]`)),
    supplier: (row["supplier"] === null ? null : architectProgramSnapshotGuardString(row["supplier"], `${at}.supplier`)),
    activityLinkIds: architectProgramSnapshotGuardArray(row["activityLinkIds"], `${at}.activityLinkIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.activityLinkIds[${index}]`)),
    installationRequirements: architectProgramSnapshotGuardArray(row["installationRequirements"], `${at}.installationRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.installationRequirements[${index}]`)),
    commissioningNotes: architectProgramSnapshotGuardArray(row["commissioningNotes"], `${at}.commissioningNotes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.commissioningNotes[${index}]`)),
    spareParts: architectProgramSnapshotGuardArray(row["spareParts"], `${at}.spareParts`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.spareParts[${index}]`)),
  };
}

export interface FlexibilityRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly flexibilityType: string;
  readonly elementIds: readonly string[];
  readonly adaptationScenarios: readonly string[];
  readonly modularityLevel: string | null;
  readonly reconfigurationTime: string | null;
  readonly costOfChange: Binary64Transport | null;
  readonly technologyReadiness: string | null;
  readonly futureFunctionIds: readonly string[];
  readonly demountablePartitions: boolean;
  readonly raisedFloor: boolean;
  readonly overheadServices: boolean;
  readonly expansionDirection: readonly string[];
  readonly contractionScenario: readonly string[];
  readonly multiUsePotential: readonly string[];
  readonly furnitureStrategy: readonly string[];
  readonly infrastructureSpareCapacity: readonly string[];
  readonly leaseImplications: readonly string[];
  readonly ownerId: string | null;
}

export function parseFlexibilityRequirement(value: unknown, at = "$"): FlexibilityRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "flexibilityType", "elementIds", "adaptationScenarios", "modularityLevel", "reconfigurationTime", "costOfChange", "technologyReadiness", "futureFunctionIds", "demountablePartitions", "raisedFloor", "overheadServices", "expansionDirection", "contractionScenario", "multiUsePotential", "furnitureStrategy", "infrastructureSpareCapacity", "leaseImplications", "ownerId"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    flexibilityType: architectProgramSnapshotGuardString(row["flexibilityType"], `${at}.flexibilityType`),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    adaptationScenarios: architectProgramSnapshotGuardArray(row["adaptationScenarios"], `${at}.adaptationScenarios`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.adaptationScenarios[${index}]`)),
    modularityLevel: (row["modularityLevel"] === null ? null : architectProgramSnapshotGuardString(row["modularityLevel"], `${at}.modularityLevel`)),
    reconfigurationTime: (row["reconfigurationTime"] === null ? null : architectProgramSnapshotGuardString(row["reconfigurationTime"], `${at}.reconfigurationTime`)),
    costOfChange: (row["costOfChange"] === null ? null : parseBinary64Transport(row["costOfChange"], `${at}.costOfChange`)),
    technologyReadiness: (row["technologyReadiness"] === null ? null : architectProgramSnapshotGuardString(row["technologyReadiness"], `${at}.technologyReadiness`)),
    futureFunctionIds: architectProgramSnapshotGuardArray(row["futureFunctionIds"], `${at}.futureFunctionIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.futureFunctionIds[${index}]`)),
    demountablePartitions: architectProgramSnapshotGuardBoolean(row["demountablePartitions"], `${at}.demountablePartitions`),
    raisedFloor: architectProgramSnapshotGuardBoolean(row["raisedFloor"], `${at}.raisedFloor`),
    overheadServices: architectProgramSnapshotGuardBoolean(row["overheadServices"], `${at}.overheadServices`),
    expansionDirection: architectProgramSnapshotGuardArray(row["expansionDirection"], `${at}.expansionDirection`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.expansionDirection[${index}]`)),
    contractionScenario: architectProgramSnapshotGuardArray(row["contractionScenario"], `${at}.contractionScenario`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.contractionScenario[${index}]`)),
    multiUsePotential: architectProgramSnapshotGuardArray(row["multiUsePotential"], `${at}.multiUsePotential`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.multiUsePotential[${index}]`)),
    furnitureStrategy: architectProgramSnapshotGuardArray(row["furnitureStrategy"], `${at}.furnitureStrategy`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.furnitureStrategy[${index}]`)),
    infrastructureSpareCapacity: architectProgramSnapshotGuardArray(row["infrastructureSpareCapacity"], `${at}.infrastructureSpareCapacity`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.infrastructureSpareCapacity[${index}]`)),
    leaseImplications: architectProgramSnapshotGuardArray(row["leaseImplications"], `${at}.leaseImplications`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.leaseImplications[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
  };
}

export interface GrowthPlan {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly horizonYears: number;
  readonly growthRate: Binary64Transport | null;
  readonly headcountGrowth: QuantitySpec;
  readonly areaGrowth: QuantitySpec;
  readonly phases: readonly string[];
  readonly triggerEvents: readonly string[];
  readonly expansionElementIds: readonly string[];
  readonly reserveAreas: readonly string[];
  readonly infrastructureHeadroom: readonly string[];
  readonly budgetEnvelope: Binary64Transport | null;
  readonly fundingSources: readonly string[];
  readonly riskFactors: readonly string[];
  readonly decisionPoints: readonly string[];
  readonly scenarioIds: readonly string[];
  readonly decommissionPlan: readonly string[];
  readonly relocationStrategy: readonly string[];
  readonly stakeholderImpact: readonly string[];
  readonly regulatoryConsiderations: readonly string[];
  readonly ownerId: string | null;
}

export function parseGrowthPlan(value: unknown, at = "$"): GrowthPlan {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "horizonYears", "growthRate", "headcountGrowth", "areaGrowth", "phases", "triggerEvents", "expansionElementIds", "reserveAreas", "infrastructureHeadroom", "budgetEnvelope", "fundingSources", "riskFactors", "decisionPoints", "scenarioIds", "decommissionPlan", "relocationStrategy", "stakeholderImpact", "regulatoryConsiderations", "ownerId"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    horizonYears: architectProgramSnapshotGuardInteger(row["horizonYears"], `${at}.horizonYears`, {"minimum": 0, "maximum": 4294967295}),
    growthRate: (row["growthRate"] === null ? null : parseBinary64Transport(row["growthRate"], `${at}.growthRate`)),
    headcountGrowth: parseQuantitySpec(row["headcountGrowth"], `${at}.headcountGrowth`),
    areaGrowth: parseQuantitySpec(row["areaGrowth"], `${at}.areaGrowth`),
    phases: architectProgramSnapshotGuardArray(row["phases"], `${at}.phases`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.phases[${index}]`)),
    triggerEvents: architectProgramSnapshotGuardArray(row["triggerEvents"], `${at}.triggerEvents`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.triggerEvents[${index}]`)),
    expansionElementIds: architectProgramSnapshotGuardArray(row["expansionElementIds"], `${at}.expansionElementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.expansionElementIds[${index}]`)),
    reserveAreas: architectProgramSnapshotGuardArray(row["reserveAreas"], `${at}.reserveAreas`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.reserveAreas[${index}]`)),
    infrastructureHeadroom: architectProgramSnapshotGuardArray(row["infrastructureHeadroom"], `${at}.infrastructureHeadroom`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.infrastructureHeadroom[${index}]`)),
    budgetEnvelope: (row["budgetEnvelope"] === null ? null : parseBinary64Transport(row["budgetEnvelope"], `${at}.budgetEnvelope`)),
    fundingSources: architectProgramSnapshotGuardArray(row["fundingSources"], `${at}.fundingSources`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.fundingSources[${index}]`)),
    riskFactors: architectProgramSnapshotGuardArray(row["riskFactors"], `${at}.riskFactors`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.riskFactors[${index}]`)),
    decisionPoints: architectProgramSnapshotGuardArray(row["decisionPoints"], `${at}.decisionPoints`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.decisionPoints[${index}]`)),
    scenarioIds: architectProgramSnapshotGuardArray(row["scenarioIds"], `${at}.scenarioIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.scenarioIds[${index}]`)),
    decommissionPlan: architectProgramSnapshotGuardArray(row["decommissionPlan"], `${at}.decommissionPlan`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.decommissionPlan[${index}]`)),
    relocationStrategy: architectProgramSnapshotGuardArray(row["relocationStrategy"], `${at}.relocationStrategy`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relocationStrategy[${index}]`)),
    stakeholderImpact: architectProgramSnapshotGuardArray(row["stakeholderImpact"], `${at}.stakeholderImpact`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.stakeholderImpact[${index}]`)),
    regulatoryConsiderations: architectProgramSnapshotGuardArray(row["regulatoryConsiderations"], `${at}.regulatoryConsiderations`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.regulatoryConsiderations[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
  };
}

export interface HumanFactorRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly aspect: HumanFactorAspect;
  readonly factor: string;
  readonly userProfileIds: readonly string[];
  readonly activityIds: readonly string[];
  readonly ergonomicCriteria: readonly string[];
  readonly cognitiveLoad: string | null;
  readonly visualDemands: readonly string[];
  readonly auditoryDemands: readonly string[];
  readonly postureRequirements: readonly string[];
  readonly reachEnvelope: string | null;
  readonly lightingForTasks: readonly string[];
  readonly thermalComfort: readonly string[];
  readonly privacyNeeds: readonly string[];
  readonly socialInteraction: readonly string[];
  readonly stressFactors: readonly string[];
  readonly mitigationMeasures: readonly string[];
  readonly trainingNeeds: readonly string[];
  readonly standards: readonly string[];
  readonly researchBasis: readonly string[];
  readonly elementIds: readonly string[];
  readonly verificationMethod: string | null;
}

export function parseHumanFactorRequirement(value: unknown, at = "$"): HumanFactorRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "aspect", "factor", "userProfileIds", "activityIds", "ergonomicCriteria", "cognitiveLoad", "visualDemands", "auditoryDemands", "postureRequirements", "reachEnvelope", "lightingForTasks", "thermalComfort", "privacyNeeds", "socialInteraction", "stressFactors", "mitigationMeasures", "trainingNeeds", "standards", "researchBasis", "elementIds", "verificationMethod"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    aspect: parseHumanFactorAspect(row["aspect"], `${at}.aspect`),
    factor: architectProgramSnapshotGuardString(row["factor"], `${at}.factor`),
    userProfileIds: architectProgramSnapshotGuardArray(row["userProfileIds"], `${at}.userProfileIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.userProfileIds[${index}]`)),
    activityIds: architectProgramSnapshotGuardArray(row["activityIds"], `${at}.activityIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.activityIds[${index}]`)),
    ergonomicCriteria: architectProgramSnapshotGuardArray(row["ergonomicCriteria"], `${at}.ergonomicCriteria`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.ergonomicCriteria[${index}]`)),
    cognitiveLoad: (row["cognitiveLoad"] === null ? null : architectProgramSnapshotGuardString(row["cognitiveLoad"], `${at}.cognitiveLoad`)),
    visualDemands: architectProgramSnapshotGuardArray(row["visualDemands"], `${at}.visualDemands`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.visualDemands[${index}]`)),
    auditoryDemands: architectProgramSnapshotGuardArray(row["auditoryDemands"], `${at}.auditoryDemands`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.auditoryDemands[${index}]`)),
    postureRequirements: architectProgramSnapshotGuardArray(row["postureRequirements"], `${at}.postureRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.postureRequirements[${index}]`)),
    reachEnvelope: (row["reachEnvelope"] === null ? null : architectProgramSnapshotGuardString(row["reachEnvelope"], `${at}.reachEnvelope`)),
    lightingForTasks: architectProgramSnapshotGuardArray(row["lightingForTasks"], `${at}.lightingForTasks`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.lightingForTasks[${index}]`)),
    thermalComfort: architectProgramSnapshotGuardArray(row["thermalComfort"], `${at}.thermalComfort`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.thermalComfort[${index}]`)),
    privacyNeeds: architectProgramSnapshotGuardArray(row["privacyNeeds"], `${at}.privacyNeeds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.privacyNeeds[${index}]`)),
    socialInteraction: architectProgramSnapshotGuardArray(row["socialInteraction"], `${at}.socialInteraction`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.socialInteraction[${index}]`)),
    stressFactors: architectProgramSnapshotGuardArray(row["stressFactors"], `${at}.stressFactors`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.stressFactors[${index}]`)),
    mitigationMeasures: architectProgramSnapshotGuardArray(row["mitigationMeasures"], `${at}.mitigationMeasures`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.mitigationMeasures[${index}]`)),
    trainingNeeds: architectProgramSnapshotGuardArray(row["trainingNeeds"], `${at}.trainingNeeds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.trainingNeeds[${index}]`)),
    standards: architectProgramSnapshotGuardArray(row["standards"], `${at}.standards`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.standards[${index}]`)),
    researchBasis: architectProgramSnapshotGuardArray(row["researchBasis"], `${at}.researchBasis`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.researchBasis[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    verificationMethod: (row["verificationMethod"] === null ? null : architectProgramSnapshotGuardString(row["verificationMethod"], `${at}.verificationMethod`)),
  };
}

export interface InformationRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly informationType: string;
  readonly format: string | null;
  readonly sourceSystem: string | null;
  readonly destinationSystems: readonly string[];
  readonly updateFrequency: string | null;
  readonly retentionPeriod: string | null;
  readonly accessControls: readonly string[];
  readonly classification: string | null;
  readonly qualityCriteria: readonly string[];
  readonly metadataRequirements: readonly string[];
  readonly integrationPoints: readonly string[];
  readonly backupRequirements: readonly string[];
  readonly disasterRecovery: readonly string[];
  readonly privacyControls: readonly string[];
  readonly auditTrail: boolean;
  readonly elementIds: readonly string[];
  readonly stakeholderIds: readonly string[];
  readonly standards: readonly string[];
  readonly ownerId: string | null;
}

export function parseInformationRequirement(value: unknown, at = "$"): InformationRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "informationType", "format", "sourceSystem", "destinationSystems", "updateFrequency", "retentionPeriod", "accessControls", "classification", "qualityCriteria", "metadataRequirements", "integrationPoints", "backupRequirements", "disasterRecovery", "privacyControls", "auditTrail", "elementIds", "stakeholderIds", "standards", "ownerId"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    informationType: architectProgramSnapshotGuardString(row["informationType"], `${at}.informationType`),
    format: (row["format"] === null ? null : architectProgramSnapshotGuardString(row["format"], `${at}.format`)),
    sourceSystem: (row["sourceSystem"] === null ? null : architectProgramSnapshotGuardString(row["sourceSystem"], `${at}.sourceSystem`)),
    destinationSystems: architectProgramSnapshotGuardArray(row["destinationSystems"], `${at}.destinationSystems`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.destinationSystems[${index}]`)),
    updateFrequency: (row["updateFrequency"] === null ? null : architectProgramSnapshotGuardString(row["updateFrequency"], `${at}.updateFrequency`)),
    retentionPeriod: (row["retentionPeriod"] === null ? null : architectProgramSnapshotGuardString(row["retentionPeriod"], `${at}.retentionPeriod`)),
    accessControls: architectProgramSnapshotGuardArray(row["accessControls"], `${at}.accessControls`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.accessControls[${index}]`)),
    classification: (row["classification"] === null ? null : architectProgramSnapshotGuardString(row["classification"], `${at}.classification`)),
    qualityCriteria: architectProgramSnapshotGuardArray(row["qualityCriteria"], `${at}.qualityCriteria`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.qualityCriteria[${index}]`)),
    metadataRequirements: architectProgramSnapshotGuardArray(row["metadataRequirements"], `${at}.metadataRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.metadataRequirements[${index}]`)),
    integrationPoints: architectProgramSnapshotGuardArray(row["integrationPoints"], `${at}.integrationPoints`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.integrationPoints[${index}]`)),
    backupRequirements: architectProgramSnapshotGuardArray(row["backupRequirements"], `${at}.backupRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.backupRequirements[${index}]`)),
    disasterRecovery: architectProgramSnapshotGuardArray(row["disasterRecovery"], `${at}.disasterRecovery`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.disasterRecovery[${index}]`)),
    privacyControls: architectProgramSnapshotGuardArray(row["privacyControls"], `${at}.privacyControls`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.privacyControls[${index}]`)),
    auditTrail: architectProgramSnapshotGuardBoolean(row["auditTrail"], `${at}.auditTrail`),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    stakeholderIds: architectProgramSnapshotGuardArray(row["stakeholderIds"], `${at}.stakeholderIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.stakeholderIds[${index}]`)),
    standards: architectProgramSnapshotGuardArray(row["standards"], `${at}.standards`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.standards[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
  };
}

export interface InfrastructureRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly system: string;
  readonly category: string;
  readonly capacity: QuantitySpec;
  readonly redundancy: string | null;
  readonly distribution: readonly string[];
  readonly entryPoints: readonly string[];
  readonly utilitySource: string | null;
  readonly standbyPower: boolean;
  readonly monitoring: readonly string[];
  readonly maintenanceAccess: readonly string[];
  readonly standards: readonly string[];
  readonly elementIds: readonly string[];
  readonly peakDemand: Binary64Transport | null;
  readonly diversityFactor: Binary64Transport | null;
  readonly futureExpansion: readonly string[];
  readonly interfaceRequirements: readonly string[];
  readonly commissioning: readonly string[];
  readonly lifecycleCost: Binary64Transport | null;
  readonly ownerId: string | null;
}

export function parseInfrastructureRequirement(value: unknown, at = "$"): InfrastructureRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "system", "category", "capacity", "redundancy", "distribution", "entryPoints", "utilitySource", "standbyPower", "monitoring", "maintenanceAccess", "standards", "elementIds", "peakDemand", "diversityFactor", "futureExpansion", "interfaceRequirements", "commissioning", "lifecycleCost", "ownerId"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    system: architectProgramSnapshotGuardString(row["system"], `${at}.system`),
    category: architectProgramSnapshotGuardString(row["category"], `${at}.category`),
    capacity: parseQuantitySpec(row["capacity"], `${at}.capacity`),
    redundancy: (row["redundancy"] === null ? null : architectProgramSnapshotGuardString(row["redundancy"], `${at}.redundancy`)),
    distribution: architectProgramSnapshotGuardArray(row["distribution"], `${at}.distribution`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.distribution[${index}]`)),
    entryPoints: architectProgramSnapshotGuardArray(row["entryPoints"], `${at}.entryPoints`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.entryPoints[${index}]`)),
    utilitySource: (row["utilitySource"] === null ? null : architectProgramSnapshotGuardString(row["utilitySource"], `${at}.utilitySource`)),
    standbyPower: architectProgramSnapshotGuardBoolean(row["standbyPower"], `${at}.standbyPower`),
    monitoring: architectProgramSnapshotGuardArray(row["monitoring"], `${at}.monitoring`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.monitoring[${index}]`)),
    maintenanceAccess: architectProgramSnapshotGuardArray(row["maintenanceAccess"], `${at}.maintenanceAccess`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.maintenanceAccess[${index}]`)),
    standards: architectProgramSnapshotGuardArray(row["standards"], `${at}.standards`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.standards[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    peakDemand: (row["peakDemand"] === null ? null : parseBinary64Transport(row["peakDemand"], `${at}.peakDemand`)),
    diversityFactor: (row["diversityFactor"] === null ? null : parseBinary64Transport(row["diversityFactor"], `${at}.diversityFactor`)),
    futureExpansion: architectProgramSnapshotGuardArray(row["futureExpansion"], `${at}.futureExpansion`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.futureExpansion[${index}]`)),
    interfaceRequirements: architectProgramSnapshotGuardArray(row["interfaceRequirements"], `${at}.interfaceRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.interfaceRequirements[${index}]`)),
    commissioning: architectProgramSnapshotGuardArray(row["commissioning"], `${at}.commissioning`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.commissioning[${index}]`)),
    lifecycleCost: (row["lifecycleCost"] === null ? null : parseBinary64Transport(row["lifecycleCost"], `${at}.lifecycleCost`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
  };
}

export interface OperationalRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly operation: string;
  readonly serviceLevel: string | null;
  readonly operatingHours: string | null;
  readonly staffing: QuantitySpec;
  readonly maintenanceInterval: string | null;
  readonly cleaningRegime: string | null;
  readonly turnaroundTime: string | null;
  readonly redundancy: string | null;
  readonly uptimeTarget: Binary64Transport | null;
  readonly responseTime: string | null;
  readonly equipmentIds: readonly string[];
  readonly elementIds: readonly string[];
  readonly processIds: readonly string[];
  readonly utilities: readonly string[];
  readonly wasteStreams: readonly string[];
  readonly contingencyPlan: readonly string[];
  readonly trainingRequirements: readonly string[];
  readonly sopReferences: readonly string[];
  readonly kpiTargets: readonly string[];
  readonly ownerId: string | null;
  readonly serviceCategory: string | null;
  readonly shiftPattern: string | null;
  readonly slaTarget: string | null;
  readonly escalationContactId: string | null;
}

export function parseOperationalRequirement(value: unknown, at = "$"): OperationalRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "operation", "serviceLevel", "operatingHours", "staffing", "maintenanceInterval", "cleaningRegime", "turnaroundTime", "redundancy", "uptimeTarget", "responseTime", "equipmentIds", "elementIds", "processIds", "utilities", "wasteStreams", "contingencyPlan", "trainingRequirements", "sopReferences", "kpiTargets", "ownerId", "serviceCategory", "shiftPattern", "slaTarget", "escalationContactId"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    operation: architectProgramSnapshotGuardString(row["operation"], `${at}.operation`),
    serviceLevel: (row["serviceLevel"] === null ? null : architectProgramSnapshotGuardString(row["serviceLevel"], `${at}.serviceLevel`)),
    operatingHours: (row["operatingHours"] === null ? null : architectProgramSnapshotGuardString(row["operatingHours"], `${at}.operatingHours`)),
    staffing: parseQuantitySpec(row["staffing"], `${at}.staffing`),
    maintenanceInterval: (row["maintenanceInterval"] === null ? null : architectProgramSnapshotGuardString(row["maintenanceInterval"], `${at}.maintenanceInterval`)),
    cleaningRegime: (row["cleaningRegime"] === null ? null : architectProgramSnapshotGuardString(row["cleaningRegime"], `${at}.cleaningRegime`)),
    turnaroundTime: (row["turnaroundTime"] === null ? null : architectProgramSnapshotGuardString(row["turnaroundTime"], `${at}.turnaroundTime`)),
    redundancy: (row["redundancy"] === null ? null : architectProgramSnapshotGuardString(row["redundancy"], `${at}.redundancy`)),
    uptimeTarget: (row["uptimeTarget"] === null ? null : parseBinary64Transport(row["uptimeTarget"], `${at}.uptimeTarget`)),
    responseTime: (row["responseTime"] === null ? null : architectProgramSnapshotGuardString(row["responseTime"], `${at}.responseTime`)),
    equipmentIds: architectProgramSnapshotGuardArray(row["equipmentIds"], `${at}.equipmentIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.equipmentIds[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    processIds: architectProgramSnapshotGuardArray(row["processIds"], `${at}.processIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.processIds[${index}]`)),
    utilities: architectProgramSnapshotGuardArray(row["utilities"], `${at}.utilities`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.utilities[${index}]`)),
    wasteStreams: architectProgramSnapshotGuardArray(row["wasteStreams"], `${at}.wasteStreams`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.wasteStreams[${index}]`)),
    contingencyPlan: architectProgramSnapshotGuardArray(row["contingencyPlan"], `${at}.contingencyPlan`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.contingencyPlan[${index}]`)),
    trainingRequirements: architectProgramSnapshotGuardArray(row["trainingRequirements"], `${at}.trainingRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.trainingRequirements[${index}]`)),
    sopReferences: architectProgramSnapshotGuardArray(row["sopReferences"], `${at}.sopReferences`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.sopReferences[${index}]`)),
    kpiTargets: architectProgramSnapshotGuardArray(row["kpiTargets"], `${at}.kpiTargets`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.kpiTargets[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    serviceCategory: (row["serviceCategory"] === null ? null : architectProgramSnapshotGuardString(row["serviceCategory"], `${at}.serviceCategory`)),
    shiftPattern: (row["shiftPattern"] === null ? null : architectProgramSnapshotGuardString(row["shiftPattern"], `${at}.shiftPattern`)),
    slaTarget: (row["slaTarget"] === null ? null : architectProgramSnapshotGuardString(row["slaTarget"], `${at}.slaTarget`)),
    escalationContactId: (row["escalationContactId"] === null ? null : architectProgramSnapshotGuardString(row["escalationContactId"], `${at}.escalationContactId`)),
  };
}

export interface OrganizationalRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly department: string;
  readonly reportingLine: string | null;
  readonly headcount: QuantitySpec;
  readonly growthPlanId: string | null;
  readonly workPatterns: readonly string[];
  readonly collaborationModel: string | null;
  readonly hierarchyLevels: readonly string[];
  readonly decisionMaking: readonly string[];
  readonly cultureNotes: readonly string[];
  readonly changeReadiness: string | null;
  readonly unionConsiderations: readonly string[];
  readonly trainingNeeds: readonly string[];
  readonly elementIds: readonly string[];
  readonly stakeholderIds: readonly string[];
  readonly serviceRequirementIds: readonly string[];
  readonly brandingRequirements: readonly string[];
  readonly wellnessPlugins: readonly string[];
  readonly diversityGoals: readonly string[];
  readonly ownerId: string | null;
}

export function parseOrganizationalRequirement(value: unknown, at = "$"): OrganizationalRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "department", "reportingLine", "headcount", "growthPlanId", "workPatterns", "collaborationModel", "hierarchyLevels", "decisionMaking", "cultureNotes", "changeReadiness", "unionConsiderations", "trainingNeeds", "elementIds", "stakeholderIds", "serviceRequirementIds", "brandingRequirements", "wellnessPlugins", "diversityGoals", "ownerId"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    department: architectProgramSnapshotGuardString(row["department"], `${at}.department`),
    reportingLine: (row["reportingLine"] === null ? null : architectProgramSnapshotGuardString(row["reportingLine"], `${at}.reportingLine`)),
    headcount: parseQuantitySpec(row["headcount"], `${at}.headcount`),
    growthPlanId: (row["growthPlanId"] === null ? null : architectProgramSnapshotGuardString(row["growthPlanId"], `${at}.growthPlanId`)),
    workPatterns: architectProgramSnapshotGuardArray(row["workPatterns"], `${at}.workPatterns`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.workPatterns[${index}]`)),
    collaborationModel: (row["collaborationModel"] === null ? null : architectProgramSnapshotGuardString(row["collaborationModel"], `${at}.collaborationModel`)),
    hierarchyLevels: architectProgramSnapshotGuardArray(row["hierarchyLevels"], `${at}.hierarchyLevels`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.hierarchyLevels[${index}]`)),
    decisionMaking: architectProgramSnapshotGuardArray(row["decisionMaking"], `${at}.decisionMaking`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.decisionMaking[${index}]`)),
    cultureNotes: architectProgramSnapshotGuardArray(row["cultureNotes"], `${at}.cultureNotes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.cultureNotes[${index}]`)),
    changeReadiness: (row["changeReadiness"] === null ? null : architectProgramSnapshotGuardString(row["changeReadiness"], `${at}.changeReadiness`)),
    unionConsiderations: architectProgramSnapshotGuardArray(row["unionConsiderations"], `${at}.unionConsiderations`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.unionConsiderations[${index}]`)),
    trainingNeeds: architectProgramSnapshotGuardArray(row["trainingNeeds"], `${at}.trainingNeeds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.trainingNeeds[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    stakeholderIds: architectProgramSnapshotGuardArray(row["stakeholderIds"], `${at}.stakeholderIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.stakeholderIds[${index}]`)),
    serviceRequirementIds: architectProgramSnapshotGuardArray(row["serviceRequirementIds"], `${at}.serviceRequirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.serviceRequirementIds[${index}]`)),
    brandingRequirements: architectProgramSnapshotGuardArray(row["brandingRequirements"], `${at}.brandingRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.brandingRequirements[${index}]`)),
    wellnessPlugins: architectProgramSnapshotGuardArray(row["wellnessPlugins"], `${at}.wellnessPlugins`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.wellnessPlugins[${index}]`)),
    diversityGoals: architectProgramSnapshotGuardArray(row["diversityGoals"], `${at}.diversityGoals`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.diversityGoals[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
  };
}

export interface PrivacyRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly privacyKind: PrivacyKind;
  readonly privacyType: string;
  readonly level: string | null;
  readonly subjectIds: readonly string[];
  readonly elementIds: readonly string[];
  readonly visualPrivacy: readonly string[];
  readonly acousticPrivacy: readonly string[];
  readonly dataPrivacy: readonly string[];
  readonly screeningRequired: boolean;
  readonly enclosureRequired: boolean;
  readonly accessRestrictions: readonly string[];
  readonly observationRisk: string | null;
  readonly regulatoryBasis: readonly string[];
  readonly culturalConsiderations: readonly string[];
  readonly technologyControls: readonly string[];
  readonly signage: readonly string[];
  readonly monitoringRestrictions: readonly string[];
  readonly retentionPolicy: string | null;
  readonly breachResponse: readonly string[];
  readonly ownerId: string | null;
}

export function parsePrivacyRequirement(value: unknown, at = "$"): PrivacyRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "privacyKind", "privacyType", "level", "subjectIds", "elementIds", "visualPrivacy", "acousticPrivacy", "dataPrivacy", "screeningRequired", "enclosureRequired", "accessRestrictions", "observationRisk", "regulatoryBasis", "culturalConsiderations", "technologyControls", "signage", "monitoringRestrictions", "retentionPolicy", "breachResponse", "ownerId"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    privacyKind: parsePrivacyKind(row["privacyKind"], `${at}.privacyKind`),
    privacyType: architectProgramSnapshotGuardString(row["privacyType"], `${at}.privacyType`),
    level: (row["level"] === null ? null : architectProgramSnapshotGuardString(row["level"], `${at}.level`)),
    subjectIds: architectProgramSnapshotGuardArray(row["subjectIds"], `${at}.subjectIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.subjectIds[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    visualPrivacy: architectProgramSnapshotGuardArray(row["visualPrivacy"], `${at}.visualPrivacy`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.visualPrivacy[${index}]`)),
    acousticPrivacy: architectProgramSnapshotGuardArray(row["acousticPrivacy"], `${at}.acousticPrivacy`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.acousticPrivacy[${index}]`)),
    dataPrivacy: architectProgramSnapshotGuardArray(row["dataPrivacy"], `${at}.dataPrivacy`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.dataPrivacy[${index}]`)),
    screeningRequired: architectProgramSnapshotGuardBoolean(row["screeningRequired"], `${at}.screeningRequired`),
    enclosureRequired: architectProgramSnapshotGuardBoolean(row["enclosureRequired"], `${at}.enclosureRequired`),
    accessRestrictions: architectProgramSnapshotGuardArray(row["accessRestrictions"], `${at}.accessRestrictions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.accessRestrictions[${index}]`)),
    observationRisk: (row["observationRisk"] === null ? null : architectProgramSnapshotGuardString(row["observationRisk"], `${at}.observationRisk`)),
    regulatoryBasis: architectProgramSnapshotGuardArray(row["regulatoryBasis"], `${at}.regulatoryBasis`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.regulatoryBasis[${index}]`)),
    culturalConsiderations: architectProgramSnapshotGuardArray(row["culturalConsiderations"], `${at}.culturalConsiderations`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.culturalConsiderations[${index}]`)),
    technologyControls: architectProgramSnapshotGuardArray(row["technologyControls"], `${at}.technologyControls`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.technologyControls[${index}]`)),
    signage: architectProgramSnapshotGuardArray(row["signage"], `${at}.signage`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.signage[${index}]`)),
    monitoringRestrictions: architectProgramSnapshotGuardArray(row["monitoringRestrictions"], `${at}.monitoringRestrictions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.monitoringRestrictions[${index}]`)),
    retentionPolicy: (row["retentionPolicy"] === null ? null : architectProgramSnapshotGuardString(row["retentionPolicy"], `${at}.retentionPolicy`)),
    breachResponse: architectProgramSnapshotGuardArray(row["breachResponse"], `${at}.breachResponse`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.breachResponse[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
  };
}

export interface RegulatoryRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly jurisdiction: string;
  readonly code: string;
  readonly clause: string | null;
  readonly title: string;
  readonly requirementText: TextField;
  readonly applicability: readonly string[];
  readonly elementIds: readonly string[];
  readonly complianceMethod: string | null;
  readonly evidenceRequired: readonly string[];
  readonly authority: string | null;
  readonly effectiveDate: string | null;
  readonly expiryDate: string | null;
  readonly penalties: readonly string[];
  readonly exemptions: readonly string[];
  readonly relatedRequirementIds: readonly string[];
  readonly interpretationNotes: readonly TaggedNote[];
  readonly verificationStatus: ValidationStatus;
  readonly consultantRefs: readonly string[];
  readonly updateSource: string | null;
}

export function parseRegulatoryRequirement(value: unknown, at = "$"): RegulatoryRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "jurisdiction", "code", "clause", "title", "requirementText", "applicability", "elementIds", "complianceMethod", "evidenceRequired", "authority", "effectiveDate", "expiryDate", "penalties", "exemptions", "relatedRequirementIds", "interpretationNotes", "verificationStatus", "consultantRefs", "updateSource"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    jurisdiction: architectProgramSnapshotGuardString(row["jurisdiction"], `${at}.jurisdiction`),
    code: architectProgramSnapshotGuardString(row["code"], `${at}.code`),
    clause: (row["clause"] === null ? null : architectProgramSnapshotGuardString(row["clause"], `${at}.clause`)),
    title: architectProgramSnapshotGuardString(row["title"], `${at}.title`),
    requirementText: parseTextField(row["requirementText"], `${at}.requirementText`),
    applicability: architectProgramSnapshotGuardArray(row["applicability"], `${at}.applicability`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.applicability[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    complianceMethod: (row["complianceMethod"] === null ? null : architectProgramSnapshotGuardString(row["complianceMethod"], `${at}.complianceMethod`)),
    evidenceRequired: architectProgramSnapshotGuardArray(row["evidenceRequired"], `${at}.evidenceRequired`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.evidenceRequired[${index}]`)),
    authority: (row["authority"] === null ? null : architectProgramSnapshotGuardString(row["authority"], `${at}.authority`)),
    effectiveDate: (row["effectiveDate"] === null ? null : architectProgramSnapshotGuardString(row["effectiveDate"], `${at}.effectiveDate`)),
    expiryDate: (row["expiryDate"] === null ? null : architectProgramSnapshotGuardString(row["expiryDate"], `${at}.expiryDate`)),
    penalties: architectProgramSnapshotGuardArray(row["penalties"], `${at}.penalties`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.penalties[${index}]`)),
    exemptions: architectProgramSnapshotGuardArray(row["exemptions"], `${at}.exemptions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.exemptions[${index}]`)),
    relatedRequirementIds: architectProgramSnapshotGuardArray(row["relatedRequirementIds"], `${at}.relatedRequirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedRequirementIds[${index}]`)),
    interpretationNotes: architectProgramSnapshotGuardArray(row["interpretationNotes"], `${at}.interpretationNotes`).map((item, index) => parseTaggedNote(item, `${at}.interpretationNotes[${index}]`)),
    verificationStatus: parseValidationStatus(row["verificationStatus"], `${at}.verificationStatus`),
    consultantRefs: architectProgramSnapshotGuardArray(row["consultantRefs"], `${at}.consultantRefs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.consultantRefs[${index}]`)),
    updateSource: (row["updateSource"] === null ? null : architectProgramSnapshotGuardString(row["updateSource"], `${at}.updateSource`)),
  };
}

export interface ResilienceRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly hazard: string;
  readonly riskLevel: RiskLevel;
  readonly scenario: string | null;
  readonly recoveryTime: string | null;
  readonly recoveryPoint: string | null;
  readonly redundancy: readonly string[];
  readonly hardeningMeasures: readonly string[];
  readonly backupSystems: readonly string[];
  readonly alternateSites: readonly string[];
  readonly supplyChain: readonly string[];
  readonly communicationPlan: readonly string[];
  readonly drillRequirements: readonly string[];
  readonly elementIds: readonly string[];
  readonly infrastructureIds: readonly string[];
  readonly standards: readonly string[];
  readonly insuranceImplications: readonly string[];
  readonly climateAdaptation: readonly string[];
  readonly ownerId: string | null;
  readonly verificationPlan: string | null;
}

export function parseResilienceRequirement(value: unknown, at = "$"): ResilienceRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "hazard", "riskLevel", "scenario", "recoveryTime", "recoveryPoint", "redundancy", "hardeningMeasures", "backupSystems", "alternateSites", "supplyChain", "communicationPlan", "drillRequirements", "elementIds", "infrastructureIds", "standards", "insuranceImplications", "climateAdaptation", "ownerId", "verificationPlan"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    hazard: architectProgramSnapshotGuardString(row["hazard"], `${at}.hazard`),
    riskLevel: parseRiskLevel(row["riskLevel"], `${at}.riskLevel`),
    scenario: (row["scenario"] === null ? null : architectProgramSnapshotGuardString(row["scenario"], `${at}.scenario`)),
    recoveryTime: (row["recoveryTime"] === null ? null : architectProgramSnapshotGuardString(row["recoveryTime"], `${at}.recoveryTime`)),
    recoveryPoint: (row["recoveryPoint"] === null ? null : architectProgramSnapshotGuardString(row["recoveryPoint"], `${at}.recoveryPoint`)),
    redundancy: architectProgramSnapshotGuardArray(row["redundancy"], `${at}.redundancy`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.redundancy[${index}]`)),
    hardeningMeasures: architectProgramSnapshotGuardArray(row["hardeningMeasures"], `${at}.hardeningMeasures`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.hardeningMeasures[${index}]`)),
    backupSystems: architectProgramSnapshotGuardArray(row["backupSystems"], `${at}.backupSystems`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.backupSystems[${index}]`)),
    alternateSites: architectProgramSnapshotGuardArray(row["alternateSites"], `${at}.alternateSites`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.alternateSites[${index}]`)),
    supplyChain: architectProgramSnapshotGuardArray(row["supplyChain"], `${at}.supplyChain`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.supplyChain[${index}]`)),
    communicationPlan: architectProgramSnapshotGuardArray(row["communicationPlan"], `${at}.communicationPlan`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.communicationPlan[${index}]`)),
    drillRequirements: architectProgramSnapshotGuardArray(row["drillRequirements"], `${at}.drillRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.drillRequirements[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    infrastructureIds: architectProgramSnapshotGuardArray(row["infrastructureIds"], `${at}.infrastructureIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.infrastructureIds[${index}]`)),
    standards: architectProgramSnapshotGuardArray(row["standards"], `${at}.standards`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.standards[${index}]`)),
    insuranceImplications: architectProgramSnapshotGuardArray(row["insuranceImplications"], `${at}.insuranceImplications`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.insuranceImplications[${index}]`)),
    climateAdaptation: architectProgramSnapshotGuardArray(row["climateAdaptation"], `${at}.climateAdaptation`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.climateAdaptation[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    verificationPlan: (row["verificationPlan"] === null ? null : architectProgramSnapshotGuardString(row["verificationPlan"], `${at}.verificationPlan`)),
  };
}

export interface Resource {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly code: string;
  readonly category: string;
  readonly resourceType: string;
  readonly quantity: QuantitySpec;
  readonly mobility: string | null;
  readonly sharingModel: string | null;
  readonly allocation: string | null;
  readonly elementIds: readonly string[];
  readonly activityIds: readonly string[];
  readonly userProfileIds: readonly string[];
  readonly storageRequirementId: string | null;
  readonly durability: string | null;
  readonly cleaningRequirements: readonly string[];
  readonly replacementCycle: string | null;
  readonly costPerUnit: Binary64Transport | null;
  readonly supplier: string | null;
  readonly standards: readonly string[];
  readonly ergonomicNotes: readonly string[];
  readonly customization: readonly string[];
  readonly disposalNotes: readonly string[];
  readonly furnitureClass: string | null;
  readonly ergonomicsRating: string | null;
  readonly sharingRatio: Binary64Transport | null;
}

export function parseResource(value: unknown, at = "$"): Resource {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "code", "category", "resourceType", "quantity", "mobility", "sharingModel", "allocation", "elementIds", "activityIds", "userProfileIds", "storageRequirementId", "durability", "cleaningRequirements", "replacementCycle", "costPerUnit", "supplier", "standards", "ergonomicNotes", "customization", "disposalNotes", "furnitureClass", "ergonomicsRating", "sharingRatio"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    code: architectProgramSnapshotGuardString(row["code"], `${at}.code`),
    category: architectProgramSnapshotGuardString(row["category"], `${at}.category`),
    resourceType: architectProgramSnapshotGuardString(row["resourceType"], `${at}.resourceType`),
    quantity: parseQuantitySpec(row["quantity"], `${at}.quantity`),
    mobility: (row["mobility"] === null ? null : architectProgramSnapshotGuardString(row["mobility"], `${at}.mobility`)),
    sharingModel: (row["sharingModel"] === null ? null : architectProgramSnapshotGuardString(row["sharingModel"], `${at}.sharingModel`)),
    allocation: (row["allocation"] === null ? null : architectProgramSnapshotGuardString(row["allocation"], `${at}.allocation`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    activityIds: architectProgramSnapshotGuardArray(row["activityIds"], `${at}.activityIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.activityIds[${index}]`)),
    userProfileIds: architectProgramSnapshotGuardArray(row["userProfileIds"], `${at}.userProfileIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.userProfileIds[${index}]`)),
    storageRequirementId: (row["storageRequirementId"] === null ? null : architectProgramSnapshotGuardString(row["storageRequirementId"], `${at}.storageRequirementId`)),
    durability: (row["durability"] === null ? null : architectProgramSnapshotGuardString(row["durability"], `${at}.durability`)),
    cleaningRequirements: architectProgramSnapshotGuardArray(row["cleaningRequirements"], `${at}.cleaningRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.cleaningRequirements[${index}]`)),
    replacementCycle: (row["replacementCycle"] === null ? null : architectProgramSnapshotGuardString(row["replacementCycle"], `${at}.replacementCycle`)),
    costPerUnit: (row["costPerUnit"] === null ? null : parseBinary64Transport(row["costPerUnit"], `${at}.costPerUnit`)),
    supplier: (row["supplier"] === null ? null : architectProgramSnapshotGuardString(row["supplier"], `${at}.supplier`)),
    standards: architectProgramSnapshotGuardArray(row["standards"], `${at}.standards`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.standards[${index}]`)),
    ergonomicNotes: architectProgramSnapshotGuardArray(row["ergonomicNotes"], `${at}.ergonomicNotes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.ergonomicNotes[${index}]`)),
    customization: architectProgramSnapshotGuardArray(row["customization"], `${at}.customization`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.customization[${index}]`)),
    disposalNotes: architectProgramSnapshotGuardArray(row["disposalNotes"], `${at}.disposalNotes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.disposalNotes[${index}]`)),
    furnitureClass: (row["furnitureClass"] === null ? null : architectProgramSnapshotGuardString(row["furnitureClass"], `${at}.furnitureClass`)),
    ergonomicsRating: (row["ergonomicsRating"] === null ? null : architectProgramSnapshotGuardString(row["ergonomicsRating"], `${at}.ergonomicsRating`)),
    sharingRatio: (row["sharingRatio"] === null ? null : parseBinary64Transport(row["sharingRatio"], `${at}.sharingRatio`)),
  };
}

export interface SafetyRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly safetyDomain: SafetyDomain;
  readonly hazard: string;
  readonly riskLevel: RiskLevel;
  readonly affectedElementIds: readonly string[];
  readonly affectedUserIds: readonly string[];
  readonly mitigationMeasures: readonly string[];
  readonly ppeRequirements: readonly string[];
  readonly emergencyProcedures: readonly string[];
  readonly evacuationRequirements: readonly string[];
  readonly fireProtection: readonly string[];
  readonly structuralSafety: readonly string[];
  readonly slipTripFall: readonly string[];
  readonly chemicalSafety: readonly string[];
  readonly electricalSafety: readonly string[];
  readonly machinerySafety: readonly string[];
  readonly standards: readonly string[];
  readonly inspectionFrequency: string | null;
  readonly trainingRequirements: readonly string[];
  readonly incidentReporting: readonly string[];
  readonly residualRisk: string | null;
}

export function parseSafetyRequirement(value: unknown, at = "$"): SafetyRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "safetyDomain", "hazard", "riskLevel", "affectedElementIds", "affectedUserIds", "mitigationMeasures", "ppeRequirements", "emergencyProcedures", "evacuationRequirements", "fireProtection", "structuralSafety", "slipTripFall", "chemicalSafety", "electricalSafety", "machinerySafety", "standards", "inspectionFrequency", "trainingRequirements", "incidentReporting", "residualRisk"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    safetyDomain: parseSafetyDomain(row["safetyDomain"], `${at}.safetyDomain`),
    hazard: architectProgramSnapshotGuardString(row["hazard"], `${at}.hazard`),
    riskLevel: parseRiskLevel(row["riskLevel"], `${at}.riskLevel`),
    affectedElementIds: architectProgramSnapshotGuardArray(row["affectedElementIds"], `${at}.affectedElementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.affectedElementIds[${index}]`)),
    affectedUserIds: architectProgramSnapshotGuardArray(row["affectedUserIds"], `${at}.affectedUserIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.affectedUserIds[${index}]`)),
    mitigationMeasures: architectProgramSnapshotGuardArray(row["mitigationMeasures"], `${at}.mitigationMeasures`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.mitigationMeasures[${index}]`)),
    ppeRequirements: architectProgramSnapshotGuardArray(row["ppeRequirements"], `${at}.ppeRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.ppeRequirements[${index}]`)),
    emergencyProcedures: architectProgramSnapshotGuardArray(row["emergencyProcedures"], `${at}.emergencyProcedures`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.emergencyProcedures[${index}]`)),
    evacuationRequirements: architectProgramSnapshotGuardArray(row["evacuationRequirements"], `${at}.evacuationRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.evacuationRequirements[${index}]`)),
    fireProtection: architectProgramSnapshotGuardArray(row["fireProtection"], `${at}.fireProtection`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.fireProtection[${index}]`)),
    structuralSafety: architectProgramSnapshotGuardArray(row["structuralSafety"], `${at}.structuralSafety`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.structuralSafety[${index}]`)),
    slipTripFall: architectProgramSnapshotGuardArray(row["slipTripFall"], `${at}.slipTripFall`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.slipTripFall[${index}]`)),
    chemicalSafety: architectProgramSnapshotGuardArray(row["chemicalSafety"], `${at}.chemicalSafety`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.chemicalSafety[${index}]`)),
    electricalSafety: architectProgramSnapshotGuardArray(row["electricalSafety"], `${at}.electricalSafety`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.electricalSafety[${index}]`)),
    machinerySafety: architectProgramSnapshotGuardArray(row["machinerySafety"], `${at}.machinerySafety`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.machinerySafety[${index}]`)),
    standards: architectProgramSnapshotGuardArray(row["standards"], `${at}.standards`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.standards[${index}]`)),
    inspectionFrequency: (row["inspectionFrequency"] === null ? null : architectProgramSnapshotGuardString(row["inspectionFrequency"], `${at}.inspectionFrequency`)),
    trainingRequirements: architectProgramSnapshotGuardArray(row["trainingRequirements"], `${at}.trainingRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.trainingRequirements[${index}]`)),
    incidentReporting: architectProgramSnapshotGuardArray(row["incidentReporting"], `${at}.incidentReporting`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.incidentReporting[${index}]`)),
    residualRisk: (row["residualRisk"] === null ? null : architectProgramSnapshotGuardString(row["residualRisk"], `${at}.residualRisk`)),
  };
}

export interface ScheduleRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly milestone: string;
  readonly phase: DeliveryPhase;
  readonly startDate: string | null;
  readonly endDate: string | null;
  readonly duration: string | null;
  readonly dependencies: readonly string[];
  readonly predecessors: readonly string[];
  readonly successors: readonly string[];
  readonly critical: boolean;
  readonly floatDays: number | null;
  readonly resourceRequirements: readonly string[];
  readonly occupancyImpact: readonly string[];
  readonly phasingStrategy: string | null;
  readonly decantRequirements: readonly string[];
  readonly commissioningWindow: string | null;
  readonly stakeholderIds: readonly string[];
  readonly riskIds: readonly string[];
  readonly contingencyDays: number | null;
  readonly reportingCadence: string | null;
  readonly ownerId: string | null;
}

export function parseScheduleRequirement(value: unknown, at = "$"): ScheduleRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "milestone", "phase", "startDate", "endDate", "duration", "dependencies", "predecessors", "successors", "critical", "floatDays", "resourceRequirements", "occupancyImpact", "phasingStrategy", "decantRequirements", "commissioningWindow", "stakeholderIds", "riskIds", "contingencyDays", "reportingCadence", "ownerId"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    milestone: architectProgramSnapshotGuardString(row["milestone"], `${at}.milestone`),
    phase: parseDeliveryPhase(row["phase"], `${at}.phase`),
    startDate: (row["startDate"] === null ? null : architectProgramSnapshotGuardString(row["startDate"], `${at}.startDate`)),
    endDate: (row["endDate"] === null ? null : architectProgramSnapshotGuardString(row["endDate"], `${at}.endDate`)),
    duration: (row["duration"] === null ? null : architectProgramSnapshotGuardString(row["duration"], `${at}.duration`)),
    dependencies: architectProgramSnapshotGuardArray(row["dependencies"], `${at}.dependencies`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.dependencies[${index}]`)),
    predecessors: architectProgramSnapshotGuardArray(row["predecessors"], `${at}.predecessors`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.predecessors[${index}]`)),
    successors: architectProgramSnapshotGuardArray(row["successors"], `${at}.successors`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.successors[${index}]`)),
    critical: architectProgramSnapshotGuardBoolean(row["critical"], `${at}.critical`),
    floatDays: (row["floatDays"] === null ? null : architectProgramSnapshotGuardInteger(row["floatDays"], `${at}.floatDays`, {"minimum": 0, "maximum": 4294967295})),
    resourceRequirements: architectProgramSnapshotGuardArray(row["resourceRequirements"], `${at}.resourceRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.resourceRequirements[${index}]`)),
    occupancyImpact: architectProgramSnapshotGuardArray(row["occupancyImpact"], `${at}.occupancyImpact`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.occupancyImpact[${index}]`)),
    phasingStrategy: (row["phasingStrategy"] === null ? null : architectProgramSnapshotGuardString(row["phasingStrategy"], `${at}.phasingStrategy`)),
    decantRequirements: architectProgramSnapshotGuardArray(row["decantRequirements"], `${at}.decantRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.decantRequirements[${index}]`)),
    commissioningWindow: (row["commissioningWindow"] === null ? null : architectProgramSnapshotGuardString(row["commissioningWindow"], `${at}.commissioningWindow`)),
    stakeholderIds: architectProgramSnapshotGuardArray(row["stakeholderIds"], `${at}.stakeholderIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.stakeholderIds[${index}]`)),
    riskIds: architectProgramSnapshotGuardArray(row["riskIds"], `${at}.riskIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.riskIds[${index}]`)),
    contingencyDays: (row["contingencyDays"] === null ? null : architectProgramSnapshotGuardInteger(row["contingencyDays"], `${at}.contingencyDays`, {"minimum": 0, "maximum": 4294967295})),
    reportingCadence: (row["reportingCadence"] === null ? null : architectProgramSnapshotGuardString(row["reportingCadence"], `${at}.reportingCadence`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
  };
}

export interface SecurityRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly controlKind: SecurityControlKind;
  readonly threat: string;
  readonly riskLevel: RiskLevel;
  readonly assetIds: readonly string[];
  readonly zoneIds: readonly string[];
  readonly accessLevel: AccessLevel;
  readonly perimeterControls: readonly string[];
  readonly surveillance: readonly string[];
  readonly intrusionDetection: readonly string[];
  readonly cybersecurity: readonly string[];
  readonly screening: readonly string[];
  readonly visitorManagement: readonly string[];
  readonly keyManagement: readonly string[];
  readonly standards: readonly string[];
  readonly responseProcedures: readonly string[];
  readonly drillFrequency: string | null;
  readonly liaisonContacts: readonly string[];
  readonly classifiedLevel: string | null;
  readonly redundancy: readonly string[];
  readonly auditRequirements: readonly string[];
}

export function parseSecurityRequirement(value: unknown, at = "$"): SecurityRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "controlKind", "threat", "riskLevel", "assetIds", "zoneIds", "accessLevel", "perimeterControls", "surveillance", "intrusionDetection", "cybersecurity", "screening", "visitorManagement", "keyManagement", "standards", "responseProcedures", "drillFrequency", "liaisonContacts", "classifiedLevel", "redundancy", "auditRequirements"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    controlKind: parseSecurityControlKind(row["controlKind"], `${at}.controlKind`),
    threat: architectProgramSnapshotGuardString(row["threat"], `${at}.threat`),
    riskLevel: parseRiskLevel(row["riskLevel"], `${at}.riskLevel`),
    assetIds: architectProgramSnapshotGuardArray(row["assetIds"], `${at}.assetIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.assetIds[${index}]`)),
    zoneIds: architectProgramSnapshotGuardArray(row["zoneIds"], `${at}.zoneIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.zoneIds[${index}]`)),
    accessLevel: parseAccessLevel(row["accessLevel"], `${at}.accessLevel`),
    perimeterControls: architectProgramSnapshotGuardArray(row["perimeterControls"], `${at}.perimeterControls`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.perimeterControls[${index}]`)),
    surveillance: architectProgramSnapshotGuardArray(row["surveillance"], `${at}.surveillance`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.surveillance[${index}]`)),
    intrusionDetection: architectProgramSnapshotGuardArray(row["intrusionDetection"], `${at}.intrusionDetection`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.intrusionDetection[${index}]`)),
    cybersecurity: architectProgramSnapshotGuardArray(row["cybersecurity"], `${at}.cybersecurity`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.cybersecurity[${index}]`)),
    screening: architectProgramSnapshotGuardArray(row["screening"], `${at}.screening`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.screening[${index}]`)),
    visitorManagement: architectProgramSnapshotGuardArray(row["visitorManagement"], `${at}.visitorManagement`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.visitorManagement[${index}]`)),
    keyManagement: architectProgramSnapshotGuardArray(row["keyManagement"], `${at}.keyManagement`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.keyManagement[${index}]`)),
    standards: architectProgramSnapshotGuardArray(row["standards"], `${at}.standards`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.standards[${index}]`)),
    responseProcedures: architectProgramSnapshotGuardArray(row["responseProcedures"], `${at}.responseProcedures`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.responseProcedures[${index}]`)),
    drillFrequency: (row["drillFrequency"] === null ? null : architectProgramSnapshotGuardString(row["drillFrequency"], `${at}.drillFrequency`)),
    liaisonContacts: architectProgramSnapshotGuardArray(row["liaisonContacts"], `${at}.liaisonContacts`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.liaisonContacts[${index}]`)),
    classifiedLevel: (row["classifiedLevel"] === null ? null : architectProgramSnapshotGuardString(row["classifiedLevel"], `${at}.classifiedLevel`)),
    redundancy: architectProgramSnapshotGuardArray(row["redundancy"], `${at}.redundancy`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.redundancy[${index}]`)),
    auditRequirements: architectProgramSnapshotGuardArray(row["auditRequirements"], `${at}.auditRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.auditRequirements[${index}]`)),
  };
}

export interface ServiceRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly serviceName: string;
  readonly serviceType: string;
  readonly provider: string | null;
  readonly serviceLevel: string | null;
  readonly operatingHours: string | null;
  readonly capacity: QuantitySpec;
  readonly responseTime: string | null;
  readonly queueManagement: readonly string[];
  readonly customerProfiles: readonly string[];
  readonly elementIds: readonly string[];
  readonly equipmentIds: readonly string[];
  readonly staffing: QuantitySpec;
  readonly qualityMetrics: readonly string[];
  readonly costModel: string | null;
  readonly contractRefs: readonly string[];
  readonly dependencies: readonly string[];
  readonly failureImpact: string | null;
  readonly backupService: readonly string[];
  readonly feedbackChannels: readonly string[];
}

export function parseServiceRequirement(value: unknown, at = "$"): ServiceRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "serviceName", "serviceType", "provider", "serviceLevel", "operatingHours", "capacity", "responseTime", "queueManagement", "customerProfiles", "elementIds", "equipmentIds", "staffing", "qualityMetrics", "costModel", "contractRefs", "dependencies", "failureImpact", "backupService", "feedbackChannels"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    serviceName: architectProgramSnapshotGuardString(row["serviceName"], `${at}.serviceName`),
    serviceType: architectProgramSnapshotGuardString(row["serviceType"], `${at}.serviceType`),
    provider: (row["provider"] === null ? null : architectProgramSnapshotGuardString(row["provider"], `${at}.provider`)),
    serviceLevel: (row["serviceLevel"] === null ? null : architectProgramSnapshotGuardString(row["serviceLevel"], `${at}.serviceLevel`)),
    operatingHours: (row["operatingHours"] === null ? null : architectProgramSnapshotGuardString(row["operatingHours"], `${at}.operatingHours`)),
    capacity: parseQuantitySpec(row["capacity"], `${at}.capacity`),
    responseTime: (row["responseTime"] === null ? null : architectProgramSnapshotGuardString(row["responseTime"], `${at}.responseTime`)),
    queueManagement: architectProgramSnapshotGuardArray(row["queueManagement"], `${at}.queueManagement`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.queueManagement[${index}]`)),
    customerProfiles: architectProgramSnapshotGuardArray(row["customerProfiles"], `${at}.customerProfiles`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.customerProfiles[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    equipmentIds: architectProgramSnapshotGuardArray(row["equipmentIds"], `${at}.equipmentIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.equipmentIds[${index}]`)),
    staffing: parseQuantitySpec(row["staffing"], `${at}.staffing`),
    qualityMetrics: architectProgramSnapshotGuardArray(row["qualityMetrics"], `${at}.qualityMetrics`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.qualityMetrics[${index}]`)),
    costModel: (row["costModel"] === null ? null : architectProgramSnapshotGuardString(row["costModel"], `${at}.costModel`)),
    contractRefs: architectProgramSnapshotGuardArray(row["contractRefs"], `${at}.contractRefs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.contractRefs[${index}]`)),
    dependencies: architectProgramSnapshotGuardArray(row["dependencies"], `${at}.dependencies`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.dependencies[${index}]`)),
    failureImpact: (row["failureImpact"] === null ? null : architectProgramSnapshotGuardString(row["failureImpact"], `${at}.failureImpact`)),
    backupService: architectProgramSnapshotGuardArray(row["backupService"], `${at}.backupService`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.backupService[${index}]`)),
    feedbackChannels: architectProgramSnapshotGuardArray(row["feedbackChannels"], `${at}.feedbackChannels`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.feedbackChannels[${index}]`)),
  };
}

export interface SiteContext {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly siteName: string;
  readonly address: string | null;
  readonly latitude: Binary64Transport | null;
  readonly longitude: Binary64Transport | null;
  readonly elevationM: Binary64Transport | null;
  readonly climateZone: string | null;
  readonly seismicZone: string | null;
  readonly floodRisk: string | null;
  readonly soilConditions: readonly string[];
  readonly utilitiesAvailable: readonly string[];
  readonly accessRoads: readonly string[];
  readonly publicTransit: readonly string[];
  readonly neighbors: readonly string[];
  readonly views: readonly string[];
  readonly noiseSources: readonly string[];
  readonly environmentalConstraints: readonly string[];
  readonly heritageConstraints: readonly string[];
  readonly zoning: string | null;
  readonly maxHeightM: Binary64Transport | null;
  readonly maxCoverage: Binary64Transport | null;
}

export function parseSiteContext(value: unknown, at = "$"): SiteContext {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "siteName", "address", "latitude", "longitude", "elevationM", "climateZone", "seismicZone", "floodRisk", "soilConditions", "utilitiesAvailable", "accessRoads", "publicTransit", "neighbors", "views", "noiseSources", "environmentalConstraints", "heritageConstraints", "zoning", "maxHeightM", "maxCoverage"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    siteName: architectProgramSnapshotGuardString(row["siteName"], `${at}.siteName`),
    address: (row["address"] === null ? null : architectProgramSnapshotGuardString(row["address"], `${at}.address`)),
    latitude: (row["latitude"] === null ? null : parseBinary64Transport(row["latitude"], `${at}.latitude`)),
    longitude: (row["longitude"] === null ? null : parseBinary64Transport(row["longitude"], `${at}.longitude`)),
    elevationM: (row["elevationM"] === null ? null : parseBinary64Transport(row["elevationM"], `${at}.elevationM`)),
    climateZone: (row["climateZone"] === null ? null : architectProgramSnapshotGuardString(row["climateZone"], `${at}.climateZone`)),
    seismicZone: (row["seismicZone"] === null ? null : architectProgramSnapshotGuardString(row["seismicZone"], `${at}.seismicZone`)),
    floodRisk: (row["floodRisk"] === null ? null : architectProgramSnapshotGuardString(row["floodRisk"], `${at}.floodRisk`)),
    soilConditions: architectProgramSnapshotGuardArray(row["soilConditions"], `${at}.soilConditions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.soilConditions[${index}]`)),
    utilitiesAvailable: architectProgramSnapshotGuardArray(row["utilitiesAvailable"], `${at}.utilitiesAvailable`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.utilitiesAvailable[${index}]`)),
    accessRoads: architectProgramSnapshotGuardArray(row["accessRoads"], `${at}.accessRoads`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.accessRoads[${index}]`)),
    publicTransit: architectProgramSnapshotGuardArray(row["publicTransit"], `${at}.publicTransit`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.publicTransit[${index}]`)),
    neighbors: architectProgramSnapshotGuardArray(row["neighbors"], `${at}.neighbors`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.neighbors[${index}]`)),
    views: architectProgramSnapshotGuardArray(row["views"], `${at}.views`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.views[${index}]`)),
    noiseSources: architectProgramSnapshotGuardArray(row["noiseSources"], `${at}.noiseSources`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.noiseSources[${index}]`)),
    environmentalConstraints: architectProgramSnapshotGuardArray(row["environmentalConstraints"], `${at}.environmentalConstraints`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.environmentalConstraints[${index}]`)),
    heritageConstraints: architectProgramSnapshotGuardArray(row["heritageConstraints"], `${at}.heritageConstraints`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.heritageConstraints[${index}]`)),
    zoning: (row["zoning"] === null ? null : architectProgramSnapshotGuardString(row["zoning"], `${at}.zoning`)),
    maxHeightM: (row["maxHeightM"] === null ? null : parseBinary64Transport(row["maxHeightM"], `${at}.maxHeightM`)),
    maxCoverage: (row["maxCoverage"] === null ? null : parseBinary64Transport(row["maxCoverage"], `${at}.maxCoverage`)),
  };
}

export interface StorageRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly storedItem: string;
  readonly storageClass: StorageClass;
  readonly quantity: QuantitySpec;
  readonly volumeM3: Binary64Transport | null;
  readonly weightKg: Binary64Transport | null;
  readonly temperatureRange: string | null;
  readonly humidityRange: string | null;
  readonly securityLevel: AccessLevel;
  readonly hazardClass: string | null;
  readonly retentionPeriod: string | null;
  readonly accessFrequency: string | null;
  readonly elementIds: readonly string[];
  readonly equipmentIds: readonly string[];
  readonly handlingEquipment: readonly string[];
  readonly fireProtection: readonly string[];
  readonly ventilation: string | null;
  readonly organizationSystem: string | null;
  readonly growthAllowance: Binary64Transport | null;
  readonly regulatoryRefs: readonly string[];
  readonly ownerId: string | null;
}

export function parseStorageRequirement(value: unknown, at = "$"): StorageRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "storedItem", "storageClass", "quantity", "volumeM3", "weightKg", "temperatureRange", "humidityRange", "securityLevel", "hazardClass", "retentionPeriod", "accessFrequency", "elementIds", "equipmentIds", "handlingEquipment", "fireProtection", "ventilation", "organizationSystem", "growthAllowance", "regulatoryRefs", "ownerId"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    storedItem: architectProgramSnapshotGuardString(row["storedItem"], `${at}.storedItem`),
    storageClass: parseStorageClass(row["storageClass"], `${at}.storageClass`),
    quantity: parseQuantitySpec(row["quantity"], `${at}.quantity`),
    volumeM3: (row["volumeM3"] === null ? null : parseBinary64Transport(row["volumeM3"], `${at}.volumeM3`)),
    weightKg: (row["weightKg"] === null ? null : parseBinary64Transport(row["weightKg"], `${at}.weightKg`)),
    temperatureRange: (row["temperatureRange"] === null ? null : architectProgramSnapshotGuardString(row["temperatureRange"], `${at}.temperatureRange`)),
    humidityRange: (row["humidityRange"] === null ? null : architectProgramSnapshotGuardString(row["humidityRange"], `${at}.humidityRange`)),
    securityLevel: parseAccessLevel(row["securityLevel"], `${at}.securityLevel`),
    hazardClass: (row["hazardClass"] === null ? null : architectProgramSnapshotGuardString(row["hazardClass"], `${at}.hazardClass`)),
    retentionPeriod: (row["retentionPeriod"] === null ? null : architectProgramSnapshotGuardString(row["retentionPeriod"], `${at}.retentionPeriod`)),
    accessFrequency: (row["accessFrequency"] === null ? null : architectProgramSnapshotGuardString(row["accessFrequency"], `${at}.accessFrequency`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    equipmentIds: architectProgramSnapshotGuardArray(row["equipmentIds"], `${at}.equipmentIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.equipmentIds[${index}]`)),
    handlingEquipment: architectProgramSnapshotGuardArray(row["handlingEquipment"], `${at}.handlingEquipment`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.handlingEquipment[${index}]`)),
    fireProtection: architectProgramSnapshotGuardArray(row["fireProtection"], `${at}.fireProtection`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.fireProtection[${index}]`)),
    ventilation: (row["ventilation"] === null ? null : architectProgramSnapshotGuardString(row["ventilation"], `${at}.ventilation`)),
    organizationSystem: (row["organizationSystem"] === null ? null : architectProgramSnapshotGuardString(row["organizationSystem"], `${at}.organizationSystem`)),
    growthAllowance: (row["growthAllowance"] === null ? null : parseBinary64Transport(row["growthAllowance"], `${at}.growthAllowance`)),
    regulatoryRefs: architectProgramSnapshotGuardArray(row["regulatoryRefs"], `${at}.regulatoryRefs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.regulatoryRefs[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
  };
}

export interface SustainabilityRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly topic: string;
  readonly target: string | null;
  readonly metric: string | null;
  readonly baseline: Binary64Transport | null;
  readonly targetValue: Binary64Transport | null;
  readonly unit: string | null;
  readonly certification: readonly string[];
  readonly standards: readonly string[];
  readonly elementIds: readonly string[];
  readonly strategies: readonly string[];
  readonly materialsPreferences: readonly string[];
  readonly energyStrategy: readonly string[];
  readonly waterStrategy: readonly string[];
  readonly wasteStrategy: readonly string[];
  readonly biodiversity: readonly string[];
  readonly embodiedCarbon: Binary64Transport | null;
  readonly operationalCarbon: Binary64Transport | null;
  readonly reportingRequirements: readonly string[];
  readonly verificationPlan: string | null;
  readonly ownerId: string | null;
}

export function parseSustainabilityRequirement(value: unknown, at = "$"): SustainabilityRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "topic", "target", "metric", "baseline", "targetValue", "unit", "certification", "standards", "elementIds", "strategies", "materialsPreferences", "energyStrategy", "waterStrategy", "wasteStrategy", "biodiversity", "embodiedCarbon", "operationalCarbon", "reportingRequirements", "verificationPlan", "ownerId"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    topic: architectProgramSnapshotGuardString(row["topic"], `${at}.topic`),
    target: (row["target"] === null ? null : architectProgramSnapshotGuardString(row["target"], `${at}.target`)),
    metric: (row["metric"] === null ? null : architectProgramSnapshotGuardString(row["metric"], `${at}.metric`)),
    baseline: (row["baseline"] === null ? null : parseBinary64Transport(row["baseline"], `${at}.baseline`)),
    targetValue: (row["targetValue"] === null ? null : parseBinary64Transport(row["targetValue"], `${at}.targetValue`)),
    unit: (row["unit"] === null ? null : architectProgramSnapshotGuardString(row["unit"], `${at}.unit`)),
    certification: architectProgramSnapshotGuardArray(row["certification"], `${at}.certification`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.certification[${index}]`)),
    standards: architectProgramSnapshotGuardArray(row["standards"], `${at}.standards`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.standards[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    strategies: architectProgramSnapshotGuardArray(row["strategies"], `${at}.strategies`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.strategies[${index}]`)),
    materialsPreferences: architectProgramSnapshotGuardArray(row["materialsPreferences"], `${at}.materialsPreferences`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.materialsPreferences[${index}]`)),
    energyStrategy: architectProgramSnapshotGuardArray(row["energyStrategy"], `${at}.energyStrategy`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.energyStrategy[${index}]`)),
    waterStrategy: architectProgramSnapshotGuardArray(row["waterStrategy"], `${at}.waterStrategy`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.waterStrategy[${index}]`)),
    wasteStrategy: architectProgramSnapshotGuardArray(row["wasteStrategy"], `${at}.wasteStrategy`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.wasteStrategy[${index}]`)),
    biodiversity: architectProgramSnapshotGuardArray(row["biodiversity"], `${at}.biodiversity`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.biodiversity[${index}]`)),
    embodiedCarbon: (row["embodiedCarbon"] === null ? null : parseBinary64Transport(row["embodiedCarbon"], `${at}.embodiedCarbon`)),
    operationalCarbon: (row["operationalCarbon"] === null ? null : parseBinary64Transport(row["operationalCarbon"], `${at}.operationalCarbon`)),
    reportingRequirements: architectProgramSnapshotGuardArray(row["reportingRequirements"], `${at}.reportingRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.reportingRequirements[${index}]`)),
    verificationPlan: (row["verificationPlan"] === null ? null : architectProgramSnapshotGuardString(row["verificationPlan"], `${at}.verificationPlan`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
  };
}

export interface WayfindingRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly userProfileIds: readonly string[];
  readonly elementIds: readonly string[];
  readonly destinationTypes: readonly string[];
  readonly signageTypes: readonly string[];
  readonly languages: readonly string[];
  readonly tactileRequired: boolean;
  readonly audioRequired: boolean;
  readonly digitalWayfinding: boolean;
  readonly landmarkStrategy: readonly string[];
  readonly colorCoding: readonly string[];
  readonly symbolStandards: readonly string[];
  readonly decisionPoints: readonly string[];
  readonly maximumSignageDistanceM: Binary64Transport | null;
  readonly lightingRequirements: readonly string[];
  readonly maintenancePlan: string | null;
  readonly emergencyEgress: readonly string[];
  readonly visitorJourney: readonly string[];
  readonly staffJourney: readonly string[];
  readonly brandIntegration: readonly string[];
}

export function parseWayfindingRequirement(value: unknown, at = "$"): WayfindingRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "userProfileIds", "elementIds", "destinationTypes", "signageTypes", "languages", "tactileRequired", "audioRequired", "digitalWayfinding", "landmarkStrategy", "colorCoding", "symbolStandards", "decisionPoints", "maximumSignageDistanceM", "lightingRequirements", "maintenancePlan", "emergencyEgress", "visitorJourney", "staffJourney", "brandIntegration"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    name: architectProgramSnapshotGuardString(row["name"], `${at}.name`),
    description: row["description"] === undefined ? undefined : parseTextField(row["description"], `${at}.description`),
    status: parseLifecycleStatus(row["status"], `${at}.status`),
    priority: parsePriority(row["priority"], `${at}.priority`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    tags: row["tags"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tags[${index}]`)),
    notes: row["notes"] === undefined ? undefined : architectProgramSnapshotGuardArray(row["notes"], `${at}.notes`).map((item, index) => parseTaggedNote(item, `${at}.notes[${index}]`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
    userProfileIds: architectProgramSnapshotGuardArray(row["userProfileIds"], `${at}.userProfileIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.userProfileIds[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    destinationTypes: architectProgramSnapshotGuardArray(row["destinationTypes"], `${at}.destinationTypes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.destinationTypes[${index}]`)),
    signageTypes: architectProgramSnapshotGuardArray(row["signageTypes"], `${at}.signageTypes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.signageTypes[${index}]`)),
    languages: architectProgramSnapshotGuardArray(row["languages"], `${at}.languages`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.languages[${index}]`)),
    tactileRequired: architectProgramSnapshotGuardBoolean(row["tactileRequired"], `${at}.tactileRequired`),
    audioRequired: architectProgramSnapshotGuardBoolean(row["audioRequired"], `${at}.audioRequired`),
    digitalWayfinding: architectProgramSnapshotGuardBoolean(row["digitalWayfinding"], `${at}.digitalWayfinding`),
    landmarkStrategy: architectProgramSnapshotGuardArray(row["landmarkStrategy"], `${at}.landmarkStrategy`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.landmarkStrategy[${index}]`)),
    colorCoding: architectProgramSnapshotGuardArray(row["colorCoding"], `${at}.colorCoding`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.colorCoding[${index}]`)),
    symbolStandards: architectProgramSnapshotGuardArray(row["symbolStandards"], `${at}.symbolStandards`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.symbolStandards[${index}]`)),
    decisionPoints: architectProgramSnapshotGuardArray(row["decisionPoints"], `${at}.decisionPoints`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.decisionPoints[${index}]`)),
    maximumSignageDistanceM: (row["maximumSignageDistanceM"] === null ? null : parseBinary64Transport(row["maximumSignageDistanceM"], `${at}.maximumSignageDistanceM`)),
    lightingRequirements: architectProgramSnapshotGuardArray(row["lightingRequirements"], `${at}.lightingRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.lightingRequirements[${index}]`)),
    maintenancePlan: (row["maintenancePlan"] === null ? null : architectProgramSnapshotGuardString(row["maintenancePlan"], `${at}.maintenancePlan`)),
    emergencyEgress: architectProgramSnapshotGuardArray(row["emergencyEgress"], `${at}.emergencyEgress`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.emergencyEgress[${index}]`)),
    visitorJourney: architectProgramSnapshotGuardArray(row["visitorJourney"], `${at}.visitorJourney`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.visitorJourney[${index}]`)),
    staffJourney: architectProgramSnapshotGuardArray(row["staffJourney"], `${at}.staffJourney`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.staffJourney[${index}]`)),
    brandIntegration: architectProgramSnapshotGuardArray(row["brandIntegration"], `${at}.brandIntegration`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.brandIntegration[${index}]`)),
  };
}
