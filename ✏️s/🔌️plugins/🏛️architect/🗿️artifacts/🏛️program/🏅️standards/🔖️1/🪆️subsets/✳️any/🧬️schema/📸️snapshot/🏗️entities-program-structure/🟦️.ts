/** 🏗️ Program snapshot: the parsers of the program-structure registers (stakeholders to access rules). */
import { architectProgramSnapshotGuardArray, architectProgramSnapshotGuardBoolean, architectProgramSnapshotGuardClosed, architectProgramSnapshotGuardObject, architectProgramSnapshotGuardString } from "../🛡️guard/🟦️.ts";
import { parseTraceLink } from "../🗂️entities-records/🟦️.ts";
import type { TraceLink } from "../🗂️entities-records/🟦️.ts";
import { parseAccessLevel, parseAccessMode, parseAdjacencyKind, parseBinary64Transport, parseConnectionKind, parseEngagementLevel, parseFlowDirection, parseFlowKind, parseFunctionKind, parseInfluenceLevel, parseLifecycleStatus, parseOwnership, parsePriority, parseProgramElementKind, parseQuantitySpec, parseRelationshipKind, parseSeparationKind, parseTaggedNote, parseTextField, parseTimestampMeta, parseUserCategory, parseValidationStatus } from "../🧩️entities-shared/🟦️.ts";
import type { AccessLevel, AccessMode, AdjacencyKind, Binary64Transport, ConnectionKind, EngagementLevel, FlowDirection, FlowKind, FunctionKind, InfluenceLevel, LifecycleStatus, Ownership, Priority, ProgramElementKind, QuantitySpec, RelationshipKind, SeparationKind, TaggedNote, TextField, TimestampMeta, UserCategory, ValidationStatus } from "../🧩️entities-shared/🟦️.ts";

export interface AccessRule {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly subjectIds: readonly string[];
  readonly resourceIds: readonly string[];
  readonly accessLevel: AccessLevel;
  readonly accessMode: AccessMode;
  readonly authentication: readonly string[];
  readonly authorization: readonly string[];
  readonly timeRestrictions: readonly string[];
  readonly escortPolicy: string | null;
  readonly visitorPolicy: string | null;
  readonly emergencyOverride: boolean;
  readonly auditRequired: boolean;
  readonly badgeRequired: boolean;
  readonly biometricRequired: boolean;
  readonly zoneIds: readonly string[];
  readonly exceptions: readonly string[];
  readonly regulatoryBasis: readonly string[];
  readonly enforcementMethod: string | null;
  readonly revocationPolicy: string | null;
  readonly trainingRequired: boolean;
  readonly ownerId: string | null;
}

export function parseAccessRule(value: unknown, at = "$"): AccessRule {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "subjectIds", "resourceIds", "accessLevel", "accessMode", "authentication", "authorization", "timeRestrictions", "escortPolicy", "visitorPolicy", "emergencyOverride", "auditRequired", "badgeRequired", "biometricRequired", "zoneIds", "exceptions", "regulatoryBasis", "enforcementMethod", "revocationPolicy", "trainingRequired", "ownerId"]);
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
    subjectIds: architectProgramSnapshotGuardArray(row["subjectIds"], `${at}.subjectIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.subjectIds[${index}]`)),
    resourceIds: architectProgramSnapshotGuardArray(row["resourceIds"], `${at}.resourceIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.resourceIds[${index}]`)),
    accessLevel: parseAccessLevel(row["accessLevel"], `${at}.accessLevel`),
    accessMode: parseAccessMode(row["accessMode"], `${at}.accessMode`),
    authentication: architectProgramSnapshotGuardArray(row["authentication"], `${at}.authentication`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.authentication[${index}]`)),
    authorization: architectProgramSnapshotGuardArray(row["authorization"], `${at}.authorization`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.authorization[${index}]`)),
    timeRestrictions: architectProgramSnapshotGuardArray(row["timeRestrictions"], `${at}.timeRestrictions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.timeRestrictions[${index}]`)),
    escortPolicy: (row["escortPolicy"] === null ? null : architectProgramSnapshotGuardString(row["escortPolicy"], `${at}.escortPolicy`)),
    visitorPolicy: (row["visitorPolicy"] === null ? null : architectProgramSnapshotGuardString(row["visitorPolicy"], `${at}.visitorPolicy`)),
    emergencyOverride: architectProgramSnapshotGuardBoolean(row["emergencyOverride"], `${at}.emergencyOverride`),
    auditRequired: architectProgramSnapshotGuardBoolean(row["auditRequired"], `${at}.auditRequired`),
    badgeRequired: architectProgramSnapshotGuardBoolean(row["badgeRequired"], `${at}.badgeRequired`),
    biometricRequired: architectProgramSnapshotGuardBoolean(row["biometricRequired"], `${at}.biometricRequired`),
    zoneIds: architectProgramSnapshotGuardArray(row["zoneIds"], `${at}.zoneIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.zoneIds[${index}]`)),
    exceptions: architectProgramSnapshotGuardArray(row["exceptions"], `${at}.exceptions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.exceptions[${index}]`)),
    regulatoryBasis: architectProgramSnapshotGuardArray(row["regulatoryBasis"], `${at}.regulatoryBasis`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.regulatoryBasis[${index}]`)),
    enforcementMethod: (row["enforcementMethod"] === null ? null : architectProgramSnapshotGuardString(row["enforcementMethod"], `${at}.enforcementMethod`)),
    revocationPolicy: (row["revocationPolicy"] === null ? null : architectProgramSnapshotGuardString(row["revocationPolicy"], `${at}.revocationPolicy`)),
    trainingRequired: architectProgramSnapshotGuardBoolean(row["trainingRequired"], `${at}.trainingRequired`),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
  };
}

export interface Activity {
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
  readonly frequency: string | null;
  readonly duration: string | null;
  readonly intensity: string | null;
  readonly participants: QuantitySpec;
  readonly equipmentIds: readonly string[];
  readonly spaceRequirements: readonly string[];
  readonly environmentalNeeds: readonly string[];
  readonly privacyNeeds: readonly string[];
  readonly accessibilityNeeds: readonly string[];
  readonly adjacentActivities: readonly string[];
  readonly sequencing: readonly string[];
  readonly peakPeriods: readonly string[];
  readonly workflowSteps: readonly string[];
  readonly inputs: readonly string[];
  readonly outputs: readonly string[];
  readonly userProfileIds: readonly string[];
  readonly functionIds: readonly string[];
  readonly performanceIndicators: readonly string[];
  readonly activityType: string;
  readonly locationContext: string | null;
  readonly temporalPattern: string | null;
  readonly supervisionLevel: string | null;
}

export function parseActivity(value: unknown, at = "$"): Activity {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "code", "category", "frequency", "duration", "intensity", "participants", "equipmentIds", "spaceRequirements", "environmentalNeeds", "privacyNeeds", "accessibilityNeeds", "adjacentActivities", "sequencing", "peakPeriods", "workflowSteps", "inputs", "outputs", "userProfileIds", "functionIds", "performanceIndicators", "activityType", "locationContext", "temporalPattern", "supervisionLevel"]);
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
    frequency: (row["frequency"] === null ? null : architectProgramSnapshotGuardString(row["frequency"], `${at}.frequency`)),
    duration: (row["duration"] === null ? null : architectProgramSnapshotGuardString(row["duration"], `${at}.duration`)),
    intensity: (row["intensity"] === null ? null : architectProgramSnapshotGuardString(row["intensity"], `${at}.intensity`)),
    participants: parseQuantitySpec(row["participants"], `${at}.participants`),
    equipmentIds: architectProgramSnapshotGuardArray(row["equipmentIds"], `${at}.equipmentIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.equipmentIds[${index}]`)),
    spaceRequirements: architectProgramSnapshotGuardArray(row["spaceRequirements"], `${at}.spaceRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.spaceRequirements[${index}]`)),
    environmentalNeeds: architectProgramSnapshotGuardArray(row["environmentalNeeds"], `${at}.environmentalNeeds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.environmentalNeeds[${index}]`)),
    privacyNeeds: architectProgramSnapshotGuardArray(row["privacyNeeds"], `${at}.privacyNeeds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.privacyNeeds[${index}]`)),
    accessibilityNeeds: architectProgramSnapshotGuardArray(row["accessibilityNeeds"], `${at}.accessibilityNeeds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.accessibilityNeeds[${index}]`)),
    adjacentActivities: architectProgramSnapshotGuardArray(row["adjacentActivities"], `${at}.adjacentActivities`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.adjacentActivities[${index}]`)),
    sequencing: architectProgramSnapshotGuardArray(row["sequencing"], `${at}.sequencing`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.sequencing[${index}]`)),
    peakPeriods: architectProgramSnapshotGuardArray(row["peakPeriods"], `${at}.peakPeriods`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.peakPeriods[${index}]`)),
    workflowSteps: architectProgramSnapshotGuardArray(row["workflowSteps"], `${at}.workflowSteps`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.workflowSteps[${index}]`)),
    inputs: architectProgramSnapshotGuardArray(row["inputs"], `${at}.inputs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.inputs[${index}]`)),
    outputs: architectProgramSnapshotGuardArray(row["outputs"], `${at}.outputs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.outputs[${index}]`)),
    userProfileIds: architectProgramSnapshotGuardArray(row["userProfileIds"], `${at}.userProfileIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.userProfileIds[${index}]`)),
    functionIds: architectProgramSnapshotGuardArray(row["functionIds"], `${at}.functionIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.functionIds[${index}]`)),
    performanceIndicators: architectProgramSnapshotGuardArray(row["performanceIndicators"], `${at}.performanceIndicators`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.performanceIndicators[${index}]`)),
    activityType: architectProgramSnapshotGuardString(row["activityType"], `${at}.activityType`),
    locationContext: (row["locationContext"] === null ? null : architectProgramSnapshotGuardString(row["locationContext"], `${at}.locationContext`)),
    temporalPattern: (row["temporalPattern"] === null ? null : architectProgramSnapshotGuardString(row["temporalPattern"], `${at}.temporalPattern`)),
    supervisionLevel: (row["supervisionLevel"] === null ? null : architectProgramSnapshotGuardString(row["supervisionLevel"], `${at}.supervisionLevel`)),
  };
}

export interface Adjacency {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly elementAId: string;
  readonly elementBId: string;
  readonly kind: AdjacencyKind;
  readonly connection: ConnectionKind;
  readonly separations: readonly SeparationKind[];
  readonly weight: Binary64Transport;
  readonly rationale: TextField | null;
  readonly distanceMaxM: Binary64Transport | null;
  readonly distanceMinM: Binary64Transport | null;
  readonly levelConstraint: string | null;
  readonly accessPath: string | null;
  readonly sharedWall: boolean;
  readonly sharedEntry: boolean;
  readonly trafficIsolation: boolean;
  readonly circulationOverlap: boolean;
  readonly conflictIds: readonly string[];
  readonly normalized: boolean;
  readonly verificationStatus: ValidationStatus;
  readonly sourceRelationshipId: string | null;
  readonly internalExternalAccess: string | null;
}

export function parseAdjacency(value: unknown, at = "$"): Adjacency {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "elementAId", "elementBId", "kind", "connection", "separations", "weight", "rationale", "distanceMaxM", "distanceMinM", "levelConstraint", "accessPath", "sharedWall", "sharedEntry", "trafficIsolation", "circulationOverlap", "conflictIds", "normalized", "verificationStatus", "sourceRelationshipId", "internalExternalAccess"]);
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
    elementAId: architectProgramSnapshotGuardString(row["elementAId"], `${at}.elementAId`),
    elementBId: architectProgramSnapshotGuardString(row["elementBId"], `${at}.elementBId`),
    kind: parseAdjacencyKind(row["kind"], `${at}.kind`),
    connection: parseConnectionKind(row["connection"], `${at}.connection`),
    separations: architectProgramSnapshotGuardArray(row["separations"], `${at}.separations`).map((item, index) => parseSeparationKind(item, `${at}.separations[${index}]`)),
    weight: parseBinary64Transport(row["weight"], `${at}.weight`),
    rationale: (row["rationale"] === null ? null : parseTextField(row["rationale"], `${at}.rationale`)),
    distanceMaxM: (row["distanceMaxM"] === null ? null : parseBinary64Transport(row["distanceMaxM"], `${at}.distanceMaxM`)),
    distanceMinM: (row["distanceMinM"] === null ? null : parseBinary64Transport(row["distanceMinM"], `${at}.distanceMinM`)),
    levelConstraint: (row["levelConstraint"] === null ? null : architectProgramSnapshotGuardString(row["levelConstraint"], `${at}.levelConstraint`)),
    accessPath: (row["accessPath"] === null ? null : architectProgramSnapshotGuardString(row["accessPath"], `${at}.accessPath`)),
    sharedWall: architectProgramSnapshotGuardBoolean(row["sharedWall"], `${at}.sharedWall`),
    sharedEntry: architectProgramSnapshotGuardBoolean(row["sharedEntry"], `${at}.sharedEntry`),
    trafficIsolation: architectProgramSnapshotGuardBoolean(row["trafficIsolation"], `${at}.trafficIsolation`),
    circulationOverlap: architectProgramSnapshotGuardBoolean(row["circulationOverlap"], `${at}.circulationOverlap`),
    conflictIds: architectProgramSnapshotGuardArray(row["conflictIds"], `${at}.conflictIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.conflictIds[${index}]`)),
    normalized: architectProgramSnapshotGuardBoolean(row["normalized"], `${at}.normalized`),
    verificationStatus: parseValidationStatus(row["verificationStatus"], `${at}.verificationStatus`),
    sourceRelationshipId: (row["sourceRelationshipId"] === null ? null : architectProgramSnapshotGuardString(row["sourceRelationshipId"], `${at}.sourceRelationshipId`)),
    internalExternalAccess: (row["internalExternalAccess"] === null ? null : architectProgramSnapshotGuardString(row["internalExternalAccess"], `${at}.internalExternalAccess`)),
  };
}

export interface FlowRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly fromElementId: string;
  readonly toElementId: string;
  readonly kind: FlowKind;
  readonly flowType: string;
  readonly direction: FlowDirection;
  readonly volume: QuantitySpec;
  readonly peakRate: Binary64Transport | null;
  readonly clearWidthM: Binary64Transport | null;
  readonly clearHeightM: Binary64Transport | null;
  readonly separationRequirements: readonly SeparationKind[];
  readonly accessLevel: AccessLevel;
  readonly timeWindows: readonly string[];
  readonly equipmentClearance: string | null;
  readonly signageRequired: boolean;
  readonly escortRequired: boolean;
  readonly emergencyRoute: boolean;
  readonly barrierFree: boolean;
  readonly monitoringRequired: boolean;
  readonly processId: string | null;
  readonly conflictIds: readonly string[];
  readonly verificationMethod: string | null;
}

export function parseFlowRequirement(value: unknown, at = "$"): FlowRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "fromElementId", "toElementId", "kind", "flowType", "direction", "volume", "peakRate", "clearWidthM", "clearHeightM", "separationRequirements", "accessLevel", "timeWindows", "equipmentClearance", "signageRequired", "escortRequired", "emergencyRoute", "barrierFree", "monitoringRequired", "processId", "conflictIds", "verificationMethod"]);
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
    fromElementId: architectProgramSnapshotGuardString(row["fromElementId"], `${at}.fromElementId`),
    toElementId: architectProgramSnapshotGuardString(row["toElementId"], `${at}.toElementId`),
    kind: parseFlowKind(row["kind"], `${at}.kind`),
    flowType: architectProgramSnapshotGuardString(row["flowType"], `${at}.flowType`),
    direction: parseFlowDirection(row["direction"], `${at}.direction`),
    volume: parseQuantitySpec(row["volume"], `${at}.volume`),
    peakRate: (row["peakRate"] === null ? null : parseBinary64Transport(row["peakRate"], `${at}.peakRate`)),
    clearWidthM: (row["clearWidthM"] === null ? null : parseBinary64Transport(row["clearWidthM"], `${at}.clearWidthM`)),
    clearHeightM: (row["clearHeightM"] === null ? null : parseBinary64Transport(row["clearHeightM"], `${at}.clearHeightM`)),
    separationRequirements: architectProgramSnapshotGuardArray(row["separationRequirements"], `${at}.separationRequirements`).map((item, index) => parseSeparationKind(item, `${at}.separationRequirements[${index}]`)),
    accessLevel: parseAccessLevel(row["accessLevel"], `${at}.accessLevel`),
    timeWindows: architectProgramSnapshotGuardArray(row["timeWindows"], `${at}.timeWindows`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.timeWindows[${index}]`)),
    equipmentClearance: (row["equipmentClearance"] === null ? null : architectProgramSnapshotGuardString(row["equipmentClearance"], `${at}.equipmentClearance`)),
    signageRequired: architectProgramSnapshotGuardBoolean(row["signageRequired"], `${at}.signageRequired`),
    escortRequired: architectProgramSnapshotGuardBoolean(row["escortRequired"], `${at}.escortRequired`),
    emergencyRoute: architectProgramSnapshotGuardBoolean(row["emergencyRoute"], `${at}.emergencyRoute`),
    barrierFree: architectProgramSnapshotGuardBoolean(row["barrierFree"], `${at}.barrierFree`),
    monitoringRequired: architectProgramSnapshotGuardBoolean(row["monitoringRequired"], `${at}.monitoringRequired`),
    processId: (row["processId"] === null ? null : architectProgramSnapshotGuardString(row["processId"], `${at}.processId`)),
    conflictIds: architectProgramSnapshotGuardArray(row["conflictIds"], `${at}.conflictIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.conflictIds[${index}]`)),
    verificationMethod: (row["verificationMethod"] === null ? null : architectProgramSnapshotGuardString(row["verificationMethod"], `${at}.verificationMethod`)),
  };
}

export interface Function {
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
  readonly kind: FunctionKind;
  readonly purpose: TextField;
  readonly criticality: Priority;
  readonly performanceTargets: readonly string[];
  readonly serviceLevel: string | null;
  readonly operatingHours: string | null;
  readonly staffing: QuantitySpec;
  readonly equipmentIds: readonly string[];
  readonly resourceIds: readonly string[];
  readonly activityIds: readonly string[];
  readonly elementIds: readonly string[];
  readonly dependencies: readonly string[];
  readonly interfaces: readonly string[];
  readonly constraints: readonly string[];
  readonly qualityCriteria: readonly string[];
  readonly regulatoryRefs: readonly string[];
  readonly futureChanges: readonly string[];
  readonly ownerStakeholderId: string | null;
  readonly successMetrics: readonly string[];
  readonly hierarchyParentId: string | null;
  readonly conflictIds: readonly string[];
}

export function parseFunction(value: unknown, at = "$"): Function {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "code", "kind", "purpose", "criticality", "performanceTargets", "serviceLevel", "operatingHours", "staffing", "equipmentIds", "resourceIds", "activityIds", "elementIds", "dependencies", "interfaces", "constraints", "qualityCriteria", "regulatoryRefs", "futureChanges", "ownerStakeholderId", "successMetrics", "hierarchyParentId", "conflictIds"]);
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
    kind: parseFunctionKind(row["kind"], `${at}.kind`),
    purpose: parseTextField(row["purpose"], `${at}.purpose`),
    criticality: parsePriority(row["criticality"], `${at}.criticality`),
    performanceTargets: architectProgramSnapshotGuardArray(row["performanceTargets"], `${at}.performanceTargets`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.performanceTargets[${index}]`)),
    serviceLevel: (row["serviceLevel"] === null ? null : architectProgramSnapshotGuardString(row["serviceLevel"], `${at}.serviceLevel`)),
    operatingHours: (row["operatingHours"] === null ? null : architectProgramSnapshotGuardString(row["operatingHours"], `${at}.operatingHours`)),
    staffing: parseQuantitySpec(row["staffing"], `${at}.staffing`),
    equipmentIds: architectProgramSnapshotGuardArray(row["equipmentIds"], `${at}.equipmentIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.equipmentIds[${index}]`)),
    resourceIds: architectProgramSnapshotGuardArray(row["resourceIds"], `${at}.resourceIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.resourceIds[${index}]`)),
    activityIds: architectProgramSnapshotGuardArray(row["activityIds"], `${at}.activityIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.activityIds[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    dependencies: architectProgramSnapshotGuardArray(row["dependencies"], `${at}.dependencies`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.dependencies[${index}]`)),
    interfaces: architectProgramSnapshotGuardArray(row["interfaces"], `${at}.interfaces`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.interfaces[${index}]`)),
    constraints: architectProgramSnapshotGuardArray(row["constraints"], `${at}.constraints`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.constraints[${index}]`)),
    qualityCriteria: architectProgramSnapshotGuardArray(row["qualityCriteria"], `${at}.qualityCriteria`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.qualityCriteria[${index}]`)),
    regulatoryRefs: architectProgramSnapshotGuardArray(row["regulatoryRefs"], `${at}.regulatoryRefs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.regulatoryRefs[${index}]`)),
    futureChanges: architectProgramSnapshotGuardArray(row["futureChanges"], `${at}.futureChanges`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.futureChanges[${index}]`)),
    ownerStakeholderId: (row["ownerStakeholderId"] === null ? null : architectProgramSnapshotGuardString(row["ownerStakeholderId"], `${at}.ownerStakeholderId`)),
    successMetrics: architectProgramSnapshotGuardArray(row["successMetrics"], `${at}.successMetrics`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.successMetrics[${index}]`)),
    hierarchyParentId: (row["hierarchyParentId"] === null ? null : architectProgramSnapshotGuardString(row["hierarchyParentId"], `${at}.hierarchyParentId`)),
    conflictIds: architectProgramSnapshotGuardArray(row["conflictIds"], `${at}.conflictIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.conflictIds[${index}]`)),
  };
}

export interface Process {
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
  readonly trigger: string | null;
  readonly inputs: readonly string[];
  readonly outputs: readonly string[];
  readonly steps: readonly string[];
  readonly actors: readonly string[];
  readonly equipmentIds: readonly string[];
  readonly elementIds: readonly string[];
  readonly duration: string | null;
  readonly frequency: string | null;
  readonly criticalPath: boolean;
  readonly bottlenecks: readonly string[];
  readonly dependencies: readonly string[];
  readonly kpis: readonly string[];
  readonly automationLevel: string | null;
  readonly failureModes: readonly string[];
  readonly improvementOpportunities: readonly string[];
  readonly regulatoryRefs: readonly string[];
  readonly ownerId: string | null;
  readonly workflowType: string | null;
  readonly handoffPoints: readonly string[];
  readonly qualityGates: readonly string[];
}

export function parseProcess(value: unknown, at = "$"): Process {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "code", "category", "trigger", "inputs", "outputs", "steps", "actors", "equipmentIds", "elementIds", "duration", "frequency", "criticalPath", "bottlenecks", "dependencies", "kpis", "automationLevel", "failureModes", "improvementOpportunities", "regulatoryRefs", "ownerId", "workflowType", "handoffPoints", "qualityGates"]);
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
    trigger: (row["trigger"] === null ? null : architectProgramSnapshotGuardString(row["trigger"], `${at}.trigger`)),
    inputs: architectProgramSnapshotGuardArray(row["inputs"], `${at}.inputs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.inputs[${index}]`)),
    outputs: architectProgramSnapshotGuardArray(row["outputs"], `${at}.outputs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.outputs[${index}]`)),
    steps: architectProgramSnapshotGuardArray(row["steps"], `${at}.steps`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.steps[${index}]`)),
    actors: architectProgramSnapshotGuardArray(row["actors"], `${at}.actors`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.actors[${index}]`)),
    equipmentIds: architectProgramSnapshotGuardArray(row["equipmentIds"], `${at}.equipmentIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.equipmentIds[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    duration: (row["duration"] === null ? null : architectProgramSnapshotGuardString(row["duration"], `${at}.duration`)),
    frequency: (row["frequency"] === null ? null : architectProgramSnapshotGuardString(row["frequency"], `${at}.frequency`)),
    criticalPath: architectProgramSnapshotGuardBoolean(row["criticalPath"], `${at}.criticalPath`),
    bottlenecks: architectProgramSnapshotGuardArray(row["bottlenecks"], `${at}.bottlenecks`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.bottlenecks[${index}]`)),
    dependencies: architectProgramSnapshotGuardArray(row["dependencies"], `${at}.dependencies`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.dependencies[${index}]`)),
    kpis: architectProgramSnapshotGuardArray(row["kpis"], `${at}.kpis`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.kpis[${index}]`)),
    automationLevel: (row["automationLevel"] === null ? null : architectProgramSnapshotGuardString(row["automationLevel"], `${at}.automationLevel`)),
    failureModes: architectProgramSnapshotGuardArray(row["failureModes"], `${at}.failureModes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.failureModes[${index}]`)),
    improvementOpportunities: architectProgramSnapshotGuardArray(row["improvementOpportunities"], `${at}.improvementOpportunities`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.improvementOpportunities[${index}]`)),
    regulatoryRefs: architectProgramSnapshotGuardArray(row["regulatoryRefs"], `${at}.regulatoryRefs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.regulatoryRefs[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    workflowType: (row["workflowType"] === null ? null : architectProgramSnapshotGuardString(row["workflowType"], `${at}.workflowType`)),
    handoffPoints: architectProgramSnapshotGuardArray(row["handoffPoints"], `${at}.handoffPoints`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.handoffPoints[${index}]`)),
    qualityGates: architectProgramSnapshotGuardArray(row["qualityGates"], `${at}.qualityGates`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.qualityGates[${index}]`)),
  };
}

export interface ProgramElement {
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
  readonly kind: ProgramElementKind;
  readonly parentId: string | null;
  readonly level: string | null;
  readonly area: QuantitySpec;
  readonly volume: QuantitySpec;
  readonly height: QuantitySpec;
  readonly occupancy: QuantitySpec;
  readonly functionIds: readonly string[];
  readonly activityIds: readonly string[];
  readonly userProfileIds: readonly string[];
  readonly adjacencyIds: readonly string[];
  readonly quantityIds: readonly string[];
  readonly requirementIds: readonly string[];
  readonly locationHint: string | null;
  readonly orientation: string | null;
  readonly daylightRequirement: string | null;
  readonly acousticClass: string | null;
  readonly securityZone: string | null;
  readonly flexibilityNotes: readonly string[];
  readonly growthAllocation: string | null;
  readonly circulationRole: string | null;
  readonly visibilityLevel: string | null;
  readonly adjacencyPreferences: readonly string[];
  readonly environmentalZone: string | null;
}

export function parseProgramElement(value: unknown, at = "$"): ProgramElement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "code", "kind", "parentId", "level", "area", "volume", "height", "occupancy", "functionIds", "activityIds", "userProfileIds", "adjacencyIds", "quantityIds", "requirementIds", "locationHint", "orientation", "daylightRequirement", "acousticClass", "securityZone", "flexibilityNotes", "growthAllocation", "circulationRole", "visibilityLevel", "adjacencyPreferences", "environmentalZone"]);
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
    kind: parseProgramElementKind(row["kind"], `${at}.kind`),
    parentId: (row["parentId"] === null ? null : architectProgramSnapshotGuardString(row["parentId"], `${at}.parentId`)),
    level: (row["level"] === null ? null : architectProgramSnapshotGuardString(row["level"], `${at}.level`)),
    area: parseQuantitySpec(row["area"], `${at}.area`),
    volume: parseQuantitySpec(row["volume"], `${at}.volume`),
    height: parseQuantitySpec(row["height"], `${at}.height`),
    occupancy: parseQuantitySpec(row["occupancy"], `${at}.occupancy`),
    functionIds: architectProgramSnapshotGuardArray(row["functionIds"], `${at}.functionIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.functionIds[${index}]`)),
    activityIds: architectProgramSnapshotGuardArray(row["activityIds"], `${at}.activityIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.activityIds[${index}]`)),
    userProfileIds: architectProgramSnapshotGuardArray(row["userProfileIds"], `${at}.userProfileIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.userProfileIds[${index}]`)),
    adjacencyIds: architectProgramSnapshotGuardArray(row["adjacencyIds"], `${at}.adjacencyIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.adjacencyIds[${index}]`)),
    quantityIds: architectProgramSnapshotGuardArray(row["quantityIds"], `${at}.quantityIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.quantityIds[${index}]`)),
    requirementIds: architectProgramSnapshotGuardArray(row["requirementIds"], `${at}.requirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.requirementIds[${index}]`)),
    locationHint: (row["locationHint"] === null ? null : architectProgramSnapshotGuardString(row["locationHint"], `${at}.locationHint`)),
    orientation: (row["orientation"] === null ? null : architectProgramSnapshotGuardString(row["orientation"], `${at}.orientation`)),
    daylightRequirement: (row["daylightRequirement"] === null ? null : architectProgramSnapshotGuardString(row["daylightRequirement"], `${at}.daylightRequirement`)),
    acousticClass: (row["acousticClass"] === null ? null : architectProgramSnapshotGuardString(row["acousticClass"], `${at}.acousticClass`)),
    securityZone: (row["securityZone"] === null ? null : architectProgramSnapshotGuardString(row["securityZone"], `${at}.securityZone`)),
    flexibilityNotes: architectProgramSnapshotGuardArray(row["flexibilityNotes"], `${at}.flexibilityNotes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.flexibilityNotes[${index}]`)),
    growthAllocation: (row["growthAllocation"] === null ? null : architectProgramSnapshotGuardString(row["growthAllocation"], `${at}.growthAllocation`)),
    circulationRole: (row["circulationRole"] === null ? null : architectProgramSnapshotGuardString(row["circulationRole"], `${at}.circulationRole`)),
    visibilityLevel: (row["visibilityLevel"] === null ? null : architectProgramSnapshotGuardString(row["visibilityLevel"], `${at}.visibilityLevel`)),
    adjacencyPreferences: architectProgramSnapshotGuardArray(row["adjacencyPreferences"], `${at}.adjacencyPreferences`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.adjacencyPreferences[${index}]`)),
    environmentalZone: (row["environmentalZone"] === null ? null : architectProgramSnapshotGuardString(row["environmentalZone"], `${at}.environmentalZone`)),
  };
}

export interface QuantityRequirement {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly targetElementId: string;
  readonly metric: string;
  readonly quantity: QuantitySpec;
  readonly basis: string | null;
  readonly calculationMethod: string | null;
  readonly source: string | null;
  readonly benchmarkRef: string | null;
  readonly tolerancePercent: Binary64Transport | null;
  readonly peakFactor: Binary64Transport | null;
  readonly growthFactor: Binary64Transport | null;
  readonly unitCost: Binary64Transport | null;
  readonly currency: string | null;
  readonly verificationMethod: string | null;
  readonly relatedRequirementIds: readonly string[];
  readonly assumptions: readonly string[];
  readonly constraints: readonly string[];
  readonly schedulePhase: string | null;
  readonly responsibleParty: string | null;
  readonly lastVerified: string | null;
  readonly varianceNotes: readonly TaggedNote[];
}

export function parseQuantityRequirement(value: unknown, at = "$"): QuantityRequirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "targetElementId", "metric", "quantity", "basis", "calculationMethod", "source", "benchmarkRef", "tolerancePercent", "peakFactor", "growthFactor", "unitCost", "currency", "verificationMethod", "relatedRequirementIds", "assumptions", "constraints", "schedulePhase", "responsibleParty", "lastVerified", "varianceNotes"]);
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
    targetElementId: architectProgramSnapshotGuardString(row["targetElementId"], `${at}.targetElementId`),
    metric: architectProgramSnapshotGuardString(row["metric"], `${at}.metric`),
    quantity: parseQuantitySpec(row["quantity"], `${at}.quantity`),
    basis: (row["basis"] === null ? null : architectProgramSnapshotGuardString(row["basis"], `${at}.basis`)),
    calculationMethod: (row["calculationMethod"] === null ? null : architectProgramSnapshotGuardString(row["calculationMethod"], `${at}.calculationMethod`)),
    source: (row["source"] === null ? null : architectProgramSnapshotGuardString(row["source"], `${at}.source`)),
    benchmarkRef: (row["benchmarkRef"] === null ? null : architectProgramSnapshotGuardString(row["benchmarkRef"], `${at}.benchmarkRef`)),
    tolerancePercent: (row["tolerancePercent"] === null ? null : parseBinary64Transport(row["tolerancePercent"], `${at}.tolerancePercent`)),
    peakFactor: (row["peakFactor"] === null ? null : parseBinary64Transport(row["peakFactor"], `${at}.peakFactor`)),
    growthFactor: (row["growthFactor"] === null ? null : parseBinary64Transport(row["growthFactor"], `${at}.growthFactor`)),
    unitCost: (row["unitCost"] === null ? null : parseBinary64Transport(row["unitCost"], `${at}.unitCost`)),
    currency: (row["currency"] === null ? null : architectProgramSnapshotGuardString(row["currency"], `${at}.currency`)),
    verificationMethod: (row["verificationMethod"] === null ? null : architectProgramSnapshotGuardString(row["verificationMethod"], `${at}.verificationMethod`)),
    relatedRequirementIds: architectProgramSnapshotGuardArray(row["relatedRequirementIds"], `${at}.relatedRequirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedRequirementIds[${index}]`)),
    assumptions: architectProgramSnapshotGuardArray(row["assumptions"], `${at}.assumptions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.assumptions[${index}]`)),
    constraints: architectProgramSnapshotGuardArray(row["constraints"], `${at}.constraints`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.constraints[${index}]`)),
    schedulePhase: (row["schedulePhase"] === null ? null : architectProgramSnapshotGuardString(row["schedulePhase"], `${at}.schedulePhase`)),
    responsibleParty: (row["responsibleParty"] === null ? null : architectProgramSnapshotGuardString(row["responsibleParty"], `${at}.responsibleParty`)),
    lastVerified: (row["lastVerified"] === null ? null : architectProgramSnapshotGuardString(row["lastVerified"], `${at}.lastVerified`)),
    varianceNotes: architectProgramSnapshotGuardArray(row["varianceNotes"], `${at}.varianceNotes`).map((item, index) => parseTaggedNote(item, `${at}.varianceNotes[${index}]`)),
  };
}

export interface Relationship {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly sourceId: string;
  readonly targetId: string;
  readonly kind: RelationshipKind;
  readonly strength: Binary64Transport | null;
  readonly directional: boolean;
  readonly rationale: TextField | null;
  readonly constraints: readonly string[];
  readonly conditions: readonly string[];
  readonly relationshipPriority: Priority;
  readonly validFrom: string | null;
  readonly validUntil: string | null;
  readonly evidence: readonly string[];
  readonly conflictIds: readonly string[];
  readonly traceLinks: readonly TraceLink[];
  readonly bidirectional: boolean;
  readonly distanceConstraintM: Binary64Transport | null;
  readonly capacityConstraint: string | null;
  readonly regulatoryBasis: readonly string[];
  readonly reviewCycle: string | null;
  readonly ownerId: string | null;
  readonly proximityRequirement: TextField | null;
  readonly compatibilityRequirement: TextField | null;
  readonly incompatibilityRequirement: TextField | null;
  readonly separationRequirements: readonly SeparationKind[];
}

export function parseRelationship(value: unknown, at = "$"): Relationship {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "sourceId", "targetId", "kind", "strength", "directional", "rationale", "constraints", "conditions", "relationshipPriority", "validFrom", "validUntil", "evidence", "conflictIds", "traceLinks", "bidirectional", "distanceConstraintM", "capacityConstraint", "regulatoryBasis", "reviewCycle", "ownerId", "proximityRequirement", "compatibilityRequirement", "incompatibilityRequirement", "separationRequirements"]);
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
    sourceId: architectProgramSnapshotGuardString(row["sourceId"], `${at}.sourceId`),
    targetId: architectProgramSnapshotGuardString(row["targetId"], `${at}.targetId`),
    kind: parseRelationshipKind(row["kind"], `${at}.kind`),
    strength: (row["strength"] === null ? null : parseBinary64Transport(row["strength"], `${at}.strength`)),
    directional: architectProgramSnapshotGuardBoolean(row["directional"], `${at}.directional`),
    rationale: (row["rationale"] === null ? null : parseTextField(row["rationale"], `${at}.rationale`)),
    constraints: architectProgramSnapshotGuardArray(row["constraints"], `${at}.constraints`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.constraints[${index}]`)),
    conditions: architectProgramSnapshotGuardArray(row["conditions"], `${at}.conditions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.conditions[${index}]`)),
    relationshipPriority: parsePriority(row["relationshipPriority"], `${at}.relationshipPriority`),
    validFrom: (row["validFrom"] === null ? null : architectProgramSnapshotGuardString(row["validFrom"], `${at}.validFrom`)),
    validUntil: (row["validUntil"] === null ? null : architectProgramSnapshotGuardString(row["validUntil"], `${at}.validUntil`)),
    evidence: architectProgramSnapshotGuardArray(row["evidence"], `${at}.evidence`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.evidence[${index}]`)),
    conflictIds: architectProgramSnapshotGuardArray(row["conflictIds"], `${at}.conflictIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.conflictIds[${index}]`)),
    traceLinks: architectProgramSnapshotGuardArray(row["traceLinks"], `${at}.traceLinks`).map((item, index) => parseTraceLink(item, `${at}.traceLinks[${index}]`)),
    bidirectional: architectProgramSnapshotGuardBoolean(row["bidirectional"], `${at}.bidirectional`),
    distanceConstraintM: (row["distanceConstraintM"] === null ? null : parseBinary64Transport(row["distanceConstraintM"], `${at}.distanceConstraintM`)),
    capacityConstraint: (row["capacityConstraint"] === null ? null : architectProgramSnapshotGuardString(row["capacityConstraint"], `${at}.capacityConstraint`)),
    regulatoryBasis: architectProgramSnapshotGuardArray(row["regulatoryBasis"], `${at}.regulatoryBasis`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.regulatoryBasis[${index}]`)),
    reviewCycle: (row["reviewCycle"] === null ? null : architectProgramSnapshotGuardString(row["reviewCycle"], `${at}.reviewCycle`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    proximityRequirement: (row["proximityRequirement"] === null ? null : parseTextField(row["proximityRequirement"], `${at}.proximityRequirement`)),
    compatibilityRequirement: (row["compatibilityRequirement"] === null ? null : parseTextField(row["compatibilityRequirement"], `${at}.compatibilityRequirement`)),
    incompatibilityRequirement: (row["incompatibilityRequirement"] === null ? null : parseTextField(row["incompatibilityRequirement"], `${at}.incompatibilityRequirement`)),
    separationRequirements: architectProgramSnapshotGuardArray(row["separationRequirements"], `${at}.separationRequirements`).map((item, index) => parseSeparationKind(item, `${at}.separationRequirements[${index}]`)),
  };
}

export interface Stakeholder {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly role: string;
  readonly organization: string;
  readonly department: string | null;
  readonly contactEmail: string | null;
  readonly contactPhone: string | null;
  readonly influence: InfluenceLevel;
  readonly interest: InfluenceLevel;
  readonly engagement: EngagementLevel;
  readonly expectations: readonly string[];
  readonly concerns: readonly string[];
  readonly requirementIds: readonly string[];
  readonly decisionAuthority: boolean;
  readonly communicationPreferences: readonly string[];
  readonly reportingFrequency: string | null;
  readonly involvementPhases: readonly string[];
  readonly availability: string | null;
  readonly representativeOf: string | null;
  readonly delegatedTo: string | null;
  readonly relationshipToClient: string | null;
  readonly powerInterestNotes: readonly TaggedNote[];
  readonly stakeholderType: string;
  readonly influenceStrategy: string | null;
  readonly communicationChannels: readonly string[];
  readonly successMetrics: readonly string[];
}

export function parseStakeholder(value: unknown, at = "$"): Stakeholder {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "role", "organization", "department", "contactEmail", "contactPhone", "influence", "interest", "engagement", "expectations", "concerns", "requirementIds", "decisionAuthority", "communicationPreferences", "reportingFrequency", "involvementPhases", "availability", "representativeOf", "delegatedTo", "relationshipToClient", "powerInterestNotes", "stakeholderType", "influenceStrategy", "communicationChannels", "successMetrics"]);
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
    role: architectProgramSnapshotGuardString(row["role"], `${at}.role`),
    organization: architectProgramSnapshotGuardString(row["organization"], `${at}.organization`),
    department: (row["department"] === null ? null : architectProgramSnapshotGuardString(row["department"], `${at}.department`)),
    contactEmail: (row["contactEmail"] === null ? null : architectProgramSnapshotGuardString(row["contactEmail"], `${at}.contactEmail`)),
    contactPhone: (row["contactPhone"] === null ? null : architectProgramSnapshotGuardString(row["contactPhone"], `${at}.contactPhone`)),
    influence: parseInfluenceLevel(row["influence"], `${at}.influence`),
    interest: parseInfluenceLevel(row["interest"], `${at}.interest`),
    engagement: parseEngagementLevel(row["engagement"], `${at}.engagement`),
    expectations: architectProgramSnapshotGuardArray(row["expectations"], `${at}.expectations`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.expectations[${index}]`)),
    concerns: architectProgramSnapshotGuardArray(row["concerns"], `${at}.concerns`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.concerns[${index}]`)),
    requirementIds: architectProgramSnapshotGuardArray(row["requirementIds"], `${at}.requirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.requirementIds[${index}]`)),
    decisionAuthority: architectProgramSnapshotGuardBoolean(row["decisionAuthority"], `${at}.decisionAuthority`),
    communicationPreferences: architectProgramSnapshotGuardArray(row["communicationPreferences"], `${at}.communicationPreferences`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.communicationPreferences[${index}]`)),
    reportingFrequency: (row["reportingFrequency"] === null ? null : architectProgramSnapshotGuardString(row["reportingFrequency"], `${at}.reportingFrequency`)),
    involvementPhases: architectProgramSnapshotGuardArray(row["involvementPhases"], `${at}.involvementPhases`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.involvementPhases[${index}]`)),
    availability: (row["availability"] === null ? null : architectProgramSnapshotGuardString(row["availability"], `${at}.availability`)),
    representativeOf: (row["representativeOf"] === null ? null : architectProgramSnapshotGuardString(row["representativeOf"], `${at}.representativeOf`)),
    delegatedTo: (row["delegatedTo"] === null ? null : architectProgramSnapshotGuardString(row["delegatedTo"], `${at}.delegatedTo`)),
    relationshipToClient: (row["relationshipToClient"] === null ? null : architectProgramSnapshotGuardString(row["relationshipToClient"], `${at}.relationshipToClient`)),
    powerInterestNotes: architectProgramSnapshotGuardArray(row["powerInterestNotes"], `${at}.powerInterestNotes`).map((item, index) => parseTaggedNote(item, `${at}.powerInterestNotes[${index}]`)),
    stakeholderType: architectProgramSnapshotGuardString(row["stakeholderType"], `${at}.stakeholderType`),
    influenceStrategy: (row["influenceStrategy"] === null ? null : architectProgramSnapshotGuardString(row["influenceStrategy"], `${at}.influenceStrategy`)),
    communicationChannels: architectProgramSnapshotGuardArray(row["communicationChannels"], `${at}.communicationChannels`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.communicationChannels[${index}]`)),
    successMetrics: architectProgramSnapshotGuardArray(row["successMetrics"], `${at}.successMetrics`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.successMetrics[${index}]`)),
  };
}

export interface UserProfile {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly category: UserCategory;
  readonly demographic: string | null;
  readonly ageRange: string | null;
  readonly abilities: readonly string[];
  readonly disabilities: readonly string[];
  readonly occupation: string | null;
  readonly roleTitle: string | null;
  readonly department: string | null;
  readonly mobilityProfile: readonly string[];
  readonly sensoryProfile: readonly string[];
  readonly cognitiveProfile: readonly string[];
  readonly behavioralPatterns: readonly string[];
  readonly usageFrequency: string | null;
  readonly usageDuration: string | null;
  readonly peakUsageTimes: readonly string[];
  readonly technologyProficiency: string | null;
  readonly preferences: readonly string[];
  readonly painPoints: readonly string[];
  readonly goals: readonly string[];
  readonly activityIds: readonly string[];
  readonly researchMethod: string | null;
  readonly personaArchetype: string | null;
  readonly validated: boolean;
  readonly stakeholderIds: readonly string[];
}

export function parseUserProfile(value: unknown, at = "$"): UserProfile {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "category", "demographic", "ageRange", "abilities", "disabilities", "occupation", "roleTitle", "department", "mobilityProfile", "sensoryProfile", "cognitiveProfile", "behavioralPatterns", "usageFrequency", "usageDuration", "peakUsageTimes", "technologyProficiency", "preferences", "painPoints", "goals", "activityIds", "researchMethod", "personaArchetype", "validated", "stakeholderIds"]);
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
    category: parseUserCategory(row["category"], `${at}.category`),
    demographic: (row["demographic"] === null ? null : architectProgramSnapshotGuardString(row["demographic"], `${at}.demographic`)),
    ageRange: (row["ageRange"] === null ? null : architectProgramSnapshotGuardString(row["ageRange"], `${at}.ageRange`)),
    abilities: architectProgramSnapshotGuardArray(row["abilities"], `${at}.abilities`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.abilities[${index}]`)),
    disabilities: architectProgramSnapshotGuardArray(row["disabilities"], `${at}.disabilities`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.disabilities[${index}]`)),
    occupation: (row["occupation"] === null ? null : architectProgramSnapshotGuardString(row["occupation"], `${at}.occupation`)),
    roleTitle: (row["roleTitle"] === null ? null : architectProgramSnapshotGuardString(row["roleTitle"], `${at}.roleTitle`)),
    department: (row["department"] === null ? null : architectProgramSnapshotGuardString(row["department"], `${at}.department`)),
    mobilityProfile: architectProgramSnapshotGuardArray(row["mobilityProfile"], `${at}.mobilityProfile`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.mobilityProfile[${index}]`)),
    sensoryProfile: architectProgramSnapshotGuardArray(row["sensoryProfile"], `${at}.sensoryProfile`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.sensoryProfile[${index}]`)),
    cognitiveProfile: architectProgramSnapshotGuardArray(row["cognitiveProfile"], `${at}.cognitiveProfile`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.cognitiveProfile[${index}]`)),
    behavioralPatterns: architectProgramSnapshotGuardArray(row["behavioralPatterns"], `${at}.behavioralPatterns`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.behavioralPatterns[${index}]`)),
    usageFrequency: (row["usageFrequency"] === null ? null : architectProgramSnapshotGuardString(row["usageFrequency"], `${at}.usageFrequency`)),
    usageDuration: (row["usageDuration"] === null ? null : architectProgramSnapshotGuardString(row["usageDuration"], `${at}.usageDuration`)),
    peakUsageTimes: architectProgramSnapshotGuardArray(row["peakUsageTimes"], `${at}.peakUsageTimes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.peakUsageTimes[${index}]`)),
    technologyProficiency: (row["technologyProficiency"] === null ? null : architectProgramSnapshotGuardString(row["technologyProficiency"], `${at}.technologyProficiency`)),
    preferences: architectProgramSnapshotGuardArray(row["preferences"], `${at}.preferences`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.preferences[${index}]`)),
    painPoints: architectProgramSnapshotGuardArray(row["painPoints"], `${at}.painPoints`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.painPoints[${index}]`)),
    goals: architectProgramSnapshotGuardArray(row["goals"], `${at}.goals`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.goals[${index}]`)),
    activityIds: architectProgramSnapshotGuardArray(row["activityIds"], `${at}.activityIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.activityIds[${index}]`)),
    researchMethod: (row["researchMethod"] === null ? null : architectProgramSnapshotGuardString(row["researchMethod"], `${at}.researchMethod`)),
    personaArchetype: (row["personaArchetype"] === null ? null : architectProgramSnapshotGuardString(row["personaArchetype"], `${at}.personaArchetype`)),
    validated: architectProgramSnapshotGuardBoolean(row["validated"], `${at}.validated`),
    stakeholderIds: architectProgramSnapshotGuardArray(row["stakeholderIds"], `${at}.stakeholderIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.stakeholderIds[${index}]`)),
  };
}
