/** 🧩️ Program snapshot: the parsers of the vocabulary every register shares (enums and common value objects). */
import { architectProgramSnapshotGuardArray, architectProgramSnapshotGuardClosed, architectProgramSnapshotGuardInteger, architectProgramSnapshotGuardMember, architectProgramSnapshotGuardNumber, architectProgramSnapshotGuardObject, architectProgramSnapshotGuardRefusal, architectProgramSnapshotGuardReject, architectProgramSnapshotGuardString } from "../🛡️guard/🟦️.ts";
import { parseAnalysisRecord, parseApprovalRecord, parseArtifactRecord, parseAssumption, parseAuditEvent, parseBenchmarkRecord, parseChangeRecord, parseCollaborationRecord, parseComplianceRecord, parseConflict, parseConstraintRecord, parseDecision, parseIssue, parseKnowledgeRecord, parseMeetingRecord, parseOptionEvaluation, parsePerformanceCriterion, parsePriorityRecord, parseQualityRecord, parseReportRecord, parseRequirement, parseRisk, parseScenario, parseSearchFilter, parseStatusRecord, parseSurvey, parseTemplateRecord, parseValidationRecord, parseWorkshop } from "../🗂️entities-records/🟦️.ts";
import type { AnalysisRecord, ApprovalRecord, ArtifactRecord, Assumption, AuditEvent, BenchmarkRecord, ChangeRecord, CollaborationRecord, ComplianceRecord, Conflict, ConstraintRecord, Decision, Issue, KnowledgeRecord, MeetingRecord, OptionEvaluation, PerformanceCriterion, PriorityRecord, QualityRecord, ReportRecord, Requirement, Risk, Scenario, SearchFilter, StatusRecord, Survey, TemplateRecord, ValidationRecord, Workshop } from "../🗂️entities-records/🟦️.ts";
import { parseAccessibilityRequirement, parseCommunicationRequirement, parseCostRequirement, parseDeliveryConstraint, parseEnvironmentalRequirement, parseEquipment, parseFlexibilityRequirement, parseGrowthPlan, parseHumanFactorRequirement, parseInformationRequirement, parseInfrastructureRequirement, parseOperationalRequirement, parseOrganizationalRequirement, parsePrivacyRequirement, parseRegulatoryRequirement, parseResilienceRequirement, parseResource, parseSafetyRequirement, parseScheduleRequirement, parseSecurityRequirement, parseServiceRequirement, parseSiteContext, parseStorageRequirement, parseSustainabilityRequirement, parseWayfindingRequirement } from "../📐️entities-requirements/🟦️.ts";
import type { AccessibilityRequirement, CommunicationRequirement, CostRequirement, DeliveryConstraint, EnvironmentalRequirement, Equipment, FlexibilityRequirement, GrowthPlan, HumanFactorRequirement, InformationRequirement, InfrastructureRequirement, OperationalRequirement, OrganizationalRequirement, PrivacyRequirement, RegulatoryRequirement, ResilienceRequirement, Resource, SafetyRequirement, ScheduleRequirement, SecurityRequirement, ServiceRequirement, SiteContext, StorageRequirement, SustainabilityRequirement, WayfindingRequirement } from "../📐️entities-requirements/🟦️.ts";
import { parseAccessRule, parseActivity, parseFlowRequirement, parseFunction, parseProcess, parseProgramElement, parseQuantityRequirement, parseRelationship, parseStakeholder, parseUserProfile } from "../🏗️entities-program-structure/🟦️.ts";
import type { AccessRule, Activity, FlowRequirement, Function, Process, ProgramElement, QuantityRequirement, Relationship, Stakeholder, UserProfile } from "../🏗️entities-program-structure/🟦️.ts";

export type AccessLevel = "public" | "restricted" | "controlled" | "private" | "secure" | "emergencyOnly";

export function parseAccessLevel(value: unknown, at = "$"): AccessLevel {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["public", "restricted", "controlled", "private", "secure", "emergencyOnly"] as const);
}

export type AccessMode = "unrestricted" | "cardControlled" | "biometric" | "keyed" | "escortRequired" | "timeRestricted" | "roleBased" | "emergencyOnly";

export function parseAccessMode(value: unknown, at = "$"): AccessMode {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["unrestricted", "cardControlled", "biometric", "keyed", "escortRequired", "timeRestricted", "roleBased", "emergencyOnly"] as const);
}

export type AdjacencyKind = "required" | "preferred" | "optional" | "prohibited";

export function parseAdjacencyKind(value: unknown, at = "$"): AdjacencyKind {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["required", "preferred", "optional", "prohibited"] as const);
}

export type AnalysisKind = "gap" | "conflict" | "dependency" | "capacity" | "demand" | "utilization" | "workflow" | "risk" | "cost" | "scenario" | "sensitivity" | "impact" | "trend" | "requirementComparison" | "requirementClustering" | "requirementFiltering" | "requirementSorting" | "requirementScoring" | "requirementWeighting" | "relationshipAnalysis";

export function parseAnalysisKind(value: unknown, at = "$"): AnalysisKind {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["gap", "conflict", "dependency", "capacity", "demand", "utilization", "workflow", "risk", "cost", "scenario", "sensitivity", "impact", "trend", "requirementComparison", "requirementClustering", "requirementFiltering", "requirementSorting", "requirementScoring", "requirementWeighting", "relationshipAnalysis"] as const);
}

export type AuditAction = "created" | "updated" | "deleted" | "reviewed" | "approved" | "rejected" | "exported" | "imported" | "merged" | "archived";

export function parseAuditAction(value: unknown, at = "$"): AuditAction {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["created", "updated", "deleted", "reviewed", "approved", "rejected", "exported", "imported", "merged", "archived"] as const);
}

export type Binary64Transport = number | { readonly bits: string };

export function parseBinary64Transport(value: unknown, at = "$"): Binary64Transport {
  return ((input0: unknown) => { if (typeof input0 === "number") { try { return architectProgramSnapshotGuardNumber(input0, `${at}`); } catch (error) { if (!(error instanceof architectProgramSnapshotGuardRefusal)) throw error; } } if (typeof input0 === "object" && input0 !== null && !Array.isArray(input0)) { try { return ((row1) => ({ bits: architectProgramSnapshotGuardString(row1["bits"], `${at}.bits`, {"pattern": "^[0-9a-f]{16}$"}) }))(architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(input0, `${at}`), `${at}`, ["bits"])); } catch (error) { if (!(error instanceof architectProgramSnapshotGuardRefusal)) throw error; } } return architectProgramSnapshotGuardReject(`${at}`, "value matches no variant"); })(value);
}

export type ConflictKind = "adjacency" | "capacity" | "schedule" | "budget" | "regulatory" | "operational" | "environmental" | "security" | "priority";

export function parseConflictKind(value: unknown, at = "$"): ConflictKind {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["adjacency", "capacity", "schedule", "budget", "regulatory", "operational", "environmental", "security", "priority"] as const);
}

export type ConnectionKind = "direct" | "indirect" | "controlled" | "sharedAccess" | "none";

export function parseConnectionKind(value: unknown, at = "$"): ConnectionKind {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["direct", "indirect", "controlled", "sharedAccess", "none"] as const);
}

export type CostBasis = "capital" | "operational" | "lifecycle" | "replacement" | "maintenance";

export function parseCostBasis(value: unknown, at = "$"): CostBasis {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["capital", "operational", "lifecycle", "replacement", "maintenance"] as const);
}

export type DeliveryPhase = "concept" | "schematic" | "designDevelopment" | "constructionDocuments" | "procurement" | "construction" | "commissioning" | "occupancy";

export function parseDeliveryPhase(value: unknown, at = "$"): DeliveryPhase {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["concept", "schematic", "designDevelopment", "constructionDocuments", "procurement", "construction", "commissioning", "occupancy"] as const);
}

export type EngagementLevel = "unaware" | "resistant" | "neutral" | "supportive" | "leading";

export function parseEngagementLevel(value: unknown, at = "$"): EngagementLevel {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["unaware", "resistant", "neutral", "supportive", "leading"] as const);
}

export interface EntityHeader {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
}

export function parseEntityHeader(value: unknown, at = "$"): EntityHeader {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps"]);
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
  };
}

export type EnvironmentalParameter = "temperature" | "humidity" | "airQuality" | "lighting" | "acoustics" | "ventilation" | "radiation" | "vibration" | "pressure" | "iaq";

export function parseEnvironmentalParameter(value: unknown, at = "$"): EnvironmentalParameter {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["temperature", "humidity", "airQuality", "lighting", "acoustics", "ventilation", "radiation", "vibration", "pressure", "iaq"] as const);
}

export type FlowDirection = "oneWay" | "twoWay" | "bidirectionalPeak" | "restricted";

export function parseFlowDirection(value: unknown, at = "$"): FlowDirection {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["oneWay", "twoWay", "bidirectionalPeak", "restricted"] as const);
}

export type FlowKind = "people" | "material" | "information" | "service" | "equipment" | "waste" | "emergency" | "vehicle";

export function parseFlowKind(value: unknown, at = "$"): FlowKind {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["people", "material", "information", "service", "equipment", "waste", "emergency", "vehicle"] as const);
}

export type FunctionKind = "primary" | "secondary" | "support" | "administrative" | "service" | "technical" | "public" | "private" | "shared" | "restricted" | "temporary" | "future" | "operational" | "circulation";

export function parseFunctionKind(value: unknown, at = "$"): FunctionKind {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["primary", "secondary", "support", "administrative", "service", "technical", "public", "private", "shared", "restricted", "temporary", "future", "operational", "circulation"] as const);
}

export type HumanFactorAspect = "ergonomics" | "cognition" | "sensory" | "social" | "cultural" | "behavioral" | "physical" | "psychological" | "fatigue" | "stress";

export function parseHumanFactorAspect(value: unknown, at = "$"): HumanFactorAspect {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["ergonomics", "cognition", "sensory", "social", "cultural", "behavioral", "physical", "psychological", "fatigue", "stress"] as const);
}

export type InfluenceLevel = "low" | "medium" | "high" | "critical";

export function parseInfluenceLevel(value: unknown, at = "$"): InfluenceLevel {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["low", "medium", "high", "critical"] as const);
}

export type IssueSeverity = "cosmetic" | "minor" | "major" | "critical" | "blocker";

export function parseIssueSeverity(value: unknown, at = "$"): IssueSeverity {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["cosmetic", "minor", "major", "critical", "blocker"] as const);
}

export type LifecycleStatus = "draft" | "proposed" | "underReview" | "validated" | "approved" | "rejected" | "deferred" | "superseded" | "archived" | "open" | "closed" | "atRisk" | "blocked" | "inProgress" | "complete";

export function parseLifecycleStatus(value: unknown, at = "$"): LifecycleStatus {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["draft", "proposed", "underReview", "validated", "approved", "rejected", "deferred", "superseded", "archived", "open", "closed", "atRisk", "blocked", "inProgress", "complete"] as const);
}

export interface Ownership {
  readonly ownerId: string | null;
  readonly authorityId: string | null;
  readonly consultantIds: readonly string[];
  readonly participantIds: readonly string[];
}

export function parseOwnership(value: unknown, at = "$"): Ownership {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["ownerId", "authorityId", "consultantIds", "participantIds"]);
  return {
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    authorityId: (row["authorityId"] === null ? null : architectProgramSnapshotGuardString(row["authorityId"], `${at}.authorityId`)),
    consultantIds: architectProgramSnapshotGuardArray(row["consultantIds"], `${at}.consultantIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.consultantIds[${index}]`)),
    participantIds: architectProgramSnapshotGuardArray(row["participantIds"], `${at}.participantIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.participantIds[${index}]`)),
  };
}

export type Priority = "mandatory" | "essential" | "preferred" | "optional" | "deferred" | "prohibited";

export function parsePriority(value: unknown, at = "$"): Priority {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["mandatory", "essential", "preferred", "optional", "deferred", "prohibited"] as const);
}

export type PrivacyKind = "public" | "semiPublic" | "semiPrivate" | "private" | "confidential" | "restricted" | "anonymous";

export function parsePrivacyKind(value: unknown, at = "$"): PrivacyKind {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["public", "semiPublic", "semiPrivate", "private", "confidential", "restricted", "anonymous"] as const);
}

export type ProgramElementKind = "building" | "campus" | "floor" | "zone" | "room" | "suite" | "department" | "system" | "circulation" | "support" | "outdoor" | "furnitureGroup" | "other";

export function parseProgramElementKind(value: unknown, at = "$"): ProgramElementKind {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["building", "campus", "floor", "zone", "room", "suite", "department", "system", "circulation", "support", "outdoor", "furnitureGroup", "other"] as const);
}

export interface QuantitySpec {
  readonly min?: Binary64Transport;
  readonly max?: Binary64Transport;
  readonly target?: Binary64Transport;
  readonly current?: Binary64Transport;
  readonly forecast?: Binary64Transport;
  readonly peak?: Binary64Transport;
  readonly average?: Binary64Transport;
  readonly unit: string;
}

export function parseQuantitySpec(value: unknown, at = "$"): QuantitySpec {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["min", "max", "target", "current", "forecast", "peak", "average", "unit"]);
  return {
    min: row["min"] === undefined ? undefined : parseBinary64Transport(row["min"], `${at}.min`),
    max: row["max"] === undefined ? undefined : parseBinary64Transport(row["max"], `${at}.max`),
    target: row["target"] === undefined ? undefined : parseBinary64Transport(row["target"], `${at}.target`),
    current: row["current"] === undefined ? undefined : parseBinary64Transport(row["current"], `${at}.current`),
    forecast: row["forecast"] === undefined ? undefined : parseBinary64Transport(row["forecast"], `${at}.forecast`),
    peak: row["peak"] === undefined ? undefined : parseBinary64Transport(row["peak"], `${at}.peak`),
    average: row["average"] === undefined ? undefined : parseBinary64Transport(row["average"], `${at}.average`),
    unit: architectProgramSnapshotGuardString(row["unit"], `${at}.unit`),
  };
}

export type RegisterKey = "informationRequirement" | "sustainabilityRequirement" | "accessibilityRequirement" | "conflict" | "optionEvaluation" | "function" | "risk" | "decision" | "validationRecord" | "priorityRecord" | "flowRequirement" | "environmentalRequirement" | "workshop" | "scenario" | "benchmarkRecord" | "activity" | "infrastructureRequirement" | "organizationalRequirement" | "issue" | "approvalRecord" | "stakeholder" | "qualityRecord" | "resilienceRequirement" | "assumption" | "costRequirement" | "document" | "scheduleRequirement" | "growthPlan" | "performanceCriterion" | "operationalRequirement" | "requirement" | "siteContext" | "templateRecord" | "reportRecord" | "auditEvent" | "knowledgeRecord" | "regulatoryRequirement" | "communicationRequirement" | "resource" | "statusRecord" | "changeRecord" | "process" | "searchFilter" | "accessRule" | "privacyRequirement" | "quantityRequirement" | "analysisRecord" | "relationship" | "storageRequirement" | "meetingRecord" | "survey" | "deliveryConstraint" | "constraintRecord" | "complianceRecord" | "serviceRequirement" | "equipment" | "securityRequirement" | "collaborationRecord" | "safetyRequirement" | "userProfile" | "humanFactorRequirement" | "flexibilityRequirement" | "wayfindingRequirement" | "programElement";

export function parseRegisterKey(value: unknown, at = "$"): RegisterKey {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["informationRequirement", "sustainabilityRequirement", "accessibilityRequirement", "conflict", "optionEvaluation", "function", "risk", "decision", "validationRecord", "priorityRecord", "flowRequirement", "environmentalRequirement", "workshop", "scenario", "benchmarkRecord", "activity", "infrastructureRequirement", "organizationalRequirement", "issue", "approvalRecord", "stakeholder", "qualityRecord", "resilienceRequirement", "assumption", "costRequirement", "document", "scheduleRequirement", "growthPlan", "performanceCriterion", "operationalRequirement", "requirement", "siteContext", "templateRecord", "reportRecord", "auditEvent", "knowledgeRecord", "regulatoryRequirement", "communicationRequirement", "resource", "statusRecord", "changeRecord", "process", "searchFilter", "accessRule", "privacyRequirement", "quantityRequirement", "analysisRecord", "relationship", "storageRequirement", "meetingRecord", "survey", "deliveryConstraint", "constraintRecord", "complianceRecord", "serviceRequirement", "equipment", "securityRequirement", "collaborationRecord", "safetyRequirement", "userProfile", "humanFactorRequirement", "flexibilityRequirement", "wayfindingRequirement", "programElement"] as const);
}

export type RegisterRow = { readonly register: "informationRequirement"; readonly row: InformationRequirement } | { readonly register: "sustainabilityRequirement"; readonly row: SustainabilityRequirement } | { readonly register: "accessibilityRequirement"; readonly row: AccessibilityRequirement } | { readonly register: "conflict"; readonly row: Conflict } | { readonly register: "optionEvaluation"; readonly row: OptionEvaluation } | { readonly register: "function"; readonly row: Function } | { readonly register: "risk"; readonly row: Risk } | { readonly register: "decision"; readonly row: Decision } | { readonly register: "validationRecord"; readonly row: ValidationRecord } | { readonly register: "priorityRecord"; readonly row: PriorityRecord } | { readonly register: "flowRequirement"; readonly row: FlowRequirement } | { readonly register: "environmentalRequirement"; readonly row: EnvironmentalRequirement } | { readonly register: "workshop"; readonly row: Workshop } | { readonly register: "scenario"; readonly row: Scenario } | { readonly register: "benchmarkRecord"; readonly row: BenchmarkRecord } | { readonly register: "activity"; readonly row: Activity } | { readonly register: "infrastructureRequirement"; readonly row: InfrastructureRequirement } | { readonly register: "organizationalRequirement"; readonly row: OrganizationalRequirement } | { readonly register: "issue"; readonly row: Issue } | { readonly register: "approvalRecord"; readonly row: ApprovalRecord } | { readonly register: "stakeholder"; readonly row: Stakeholder } | { readonly register: "qualityRecord"; readonly row: QualityRecord } | { readonly register: "resilienceRequirement"; readonly row: ResilienceRequirement } | { readonly register: "assumption"; readonly row: Assumption } | { readonly register: "costRequirement"; readonly row: CostRequirement } | { readonly register: "document"; readonly row: ArtifactRecord } | { readonly register: "scheduleRequirement"; readonly row: ScheduleRequirement } | { readonly register: "growthPlan"; readonly row: GrowthPlan } | { readonly register: "performanceCriterion"; readonly row: PerformanceCriterion } | { readonly register: "operationalRequirement"; readonly row: OperationalRequirement } | { readonly register: "requirement"; readonly row: Requirement } | { readonly register: "siteContext"; readonly row: SiteContext } | { readonly register: "templateRecord"; readonly row: TemplateRecord } | { readonly register: "reportRecord"; readonly row: ReportRecord } | { readonly register: "auditEvent"; readonly row: AuditEvent } | { readonly register: "knowledgeRecord"; readonly row: KnowledgeRecord } | { readonly register: "regulatoryRequirement"; readonly row: RegulatoryRequirement } | { readonly register: "communicationRequirement"; readonly row: CommunicationRequirement } | { readonly register: "resource"; readonly row: Resource } | { readonly register: "statusRecord"; readonly row: StatusRecord } | { readonly register: "changeRecord"; readonly row: ChangeRecord } | { readonly register: "process"; readonly row: Process } | { readonly register: "searchFilter"; readonly row: SearchFilter } | { readonly register: "accessRule"; readonly row: AccessRule } | { readonly register: "privacyRequirement"; readonly row: PrivacyRequirement } | { readonly register: "quantityRequirement"; readonly row: QuantityRequirement } | { readonly register: "analysisRecord"; readonly row: AnalysisRecord } | { readonly register: "relationship"; readonly row: Relationship } | { readonly register: "storageRequirement"; readonly row: StorageRequirement } | { readonly register: "meetingRecord"; readonly row: MeetingRecord } | { readonly register: "survey"; readonly row: Survey } | { readonly register: "deliveryConstraint"; readonly row: DeliveryConstraint } | { readonly register: "constraintRecord"; readonly row: ConstraintRecord } | { readonly register: "complianceRecord"; readonly row: ComplianceRecord } | { readonly register: "serviceRequirement"; readonly row: ServiceRequirement } | { readonly register: "equipment"; readonly row: Equipment } | { readonly register: "securityRequirement"; readonly row: SecurityRequirement } | { readonly register: "collaborationRecord"; readonly row: CollaborationRecord } | { readonly register: "safetyRequirement"; readonly row: SafetyRequirement } | { readonly register: "userProfile"; readonly row: UserProfile } | { readonly register: "humanFactorRequirement"; readonly row: HumanFactorRequirement } | { readonly register: "flexibilityRequirement"; readonly row: FlexibilityRequirement } | { readonly register: "wayfindingRequirement"; readonly row: WayfindingRequirement } | { readonly register: "programElement"; readonly row: ProgramElement };

export function parseRegisterRow(value: unknown, at = "$"): RegisterRow {
  return ((row0) => { switch (architectProgramSnapshotGuardMember(row0["register"], `${at}.register`, ["informationRequirement", "sustainabilityRequirement", "accessibilityRequirement", "conflict", "optionEvaluation", "function", "risk", "decision", "validationRecord", "priorityRecord", "flowRequirement", "environmentalRequirement", "workshop", "scenario", "benchmarkRecord", "activity", "infrastructureRequirement", "organizationalRequirement", "issue", "approvalRecord", "stakeholder", "qualityRecord", "resilienceRequirement", "assumption", "costRequirement", "document", "scheduleRequirement", "growthPlan", "performanceCriterion", "operationalRequirement", "requirement", "siteContext", "templateRecord", "reportRecord", "auditEvent", "knowledgeRecord", "regulatoryRequirement", "communicationRequirement", "resource", "statusRecord", "changeRecord", "process", "searchFilter", "accessRule", "privacyRequirement", "quantityRequirement", "analysisRecord", "relationship", "storageRequirement", "meetingRecord", "survey", "deliveryConstraint", "constraintRecord", "complianceRecord", "serviceRequirement", "equipment", "securityRequirement", "collaborationRecord", "safetyRequirement", "userProfile", "humanFactorRequirement", "flexibilityRequirement", "wayfindingRequirement", "programElement"] as const)) { case "informationRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "informationRequirement", row: parseInformationRequirement(row0["row"], `${at}.row`) }; case "sustainabilityRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "sustainabilityRequirement", row: parseSustainabilityRequirement(row0["row"], `${at}.row`) }; case "accessibilityRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "accessibilityRequirement", row: parseAccessibilityRequirement(row0["row"], `${at}.row`) }; case "conflict": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "conflict", row: parseConflict(row0["row"], `${at}.row`) }; case "optionEvaluation": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "optionEvaluation", row: parseOptionEvaluation(row0["row"], `${at}.row`) }; case "function": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "function", row: parseFunction(row0["row"], `${at}.row`) }; case "risk": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "risk", row: parseRisk(row0["row"], `${at}.row`) }; case "decision": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "decision", row: parseDecision(row0["row"], `${at}.row`) }; case "validationRecord": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "validationRecord", row: parseValidationRecord(row0["row"], `${at}.row`) }; case "priorityRecord": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "priorityRecord", row: parsePriorityRecord(row0["row"], `${at}.row`) }; case "flowRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "flowRequirement", row: parseFlowRequirement(row0["row"], `${at}.row`) }; case "environmentalRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "environmentalRequirement", row: parseEnvironmentalRequirement(row0["row"], `${at}.row`) }; case "workshop": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "workshop", row: parseWorkshop(row0["row"], `${at}.row`) }; case "scenario": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "scenario", row: parseScenario(row0["row"], `${at}.row`) }; case "benchmarkRecord": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "benchmarkRecord", row: parseBenchmarkRecord(row0["row"], `${at}.row`) }; case "activity": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "activity", row: parseActivity(row0["row"], `${at}.row`) }; case "infrastructureRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "infrastructureRequirement", row: parseInfrastructureRequirement(row0["row"], `${at}.row`) }; case "organizationalRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "organizationalRequirement", row: parseOrganizationalRequirement(row0["row"], `${at}.row`) }; case "issue": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "issue", row: parseIssue(row0["row"], `${at}.row`) }; case "approvalRecord": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "approvalRecord", row: parseApprovalRecord(row0["row"], `${at}.row`) }; case "stakeholder": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "stakeholder", row: parseStakeholder(row0["row"], `${at}.row`) }; case "qualityRecord": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "qualityRecord", row: parseQualityRecord(row0["row"], `${at}.row`) }; case "resilienceRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "resilienceRequirement", row: parseResilienceRequirement(row0["row"], `${at}.row`) }; case "assumption": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "assumption", row: parseAssumption(row0["row"], `${at}.row`) }; case "costRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "costRequirement", row: parseCostRequirement(row0["row"], `${at}.row`) }; case "document": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "document", row: parseArtifactRecord(row0["row"], `${at}.row`) }; case "scheduleRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "scheduleRequirement", row: parseScheduleRequirement(row0["row"], `${at}.row`) }; case "growthPlan": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "growthPlan", row: parseGrowthPlan(row0["row"], `${at}.row`) }; case "performanceCriterion": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "performanceCriterion", row: parsePerformanceCriterion(row0["row"], `${at}.row`) }; case "operationalRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "operationalRequirement", row: parseOperationalRequirement(row0["row"], `${at}.row`) }; case "requirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "requirement", row: parseRequirement(row0["row"], `${at}.row`) }; case "siteContext": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "siteContext", row: parseSiteContext(row0["row"], `${at}.row`) }; case "templateRecord": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "templateRecord", row: parseTemplateRecord(row0["row"], `${at}.row`) }; case "reportRecord": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "reportRecord", row: parseReportRecord(row0["row"], `${at}.row`) }; case "auditEvent": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "auditEvent", row: parseAuditEvent(row0["row"], `${at}.row`) }; case "knowledgeRecord": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "knowledgeRecord", row: parseKnowledgeRecord(row0["row"], `${at}.row`) }; case "regulatoryRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "regulatoryRequirement", row: parseRegulatoryRequirement(row0["row"], `${at}.row`) }; case "communicationRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "communicationRequirement", row: parseCommunicationRequirement(row0["row"], `${at}.row`) }; case "resource": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "resource", row: parseResource(row0["row"], `${at}.row`) }; case "statusRecord": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "statusRecord", row: parseStatusRecord(row0["row"], `${at}.row`) }; case "changeRecord": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "changeRecord", row: parseChangeRecord(row0["row"], `${at}.row`) }; case "process": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "process", row: parseProcess(row0["row"], `${at}.row`) }; case "searchFilter": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "searchFilter", row: parseSearchFilter(row0["row"], `${at}.row`) }; case "accessRule": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "accessRule", row: parseAccessRule(row0["row"], `${at}.row`) }; case "privacyRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "privacyRequirement", row: parsePrivacyRequirement(row0["row"], `${at}.row`) }; case "quantityRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "quantityRequirement", row: parseQuantityRequirement(row0["row"], `${at}.row`) }; case "analysisRecord": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "analysisRecord", row: parseAnalysisRecord(row0["row"], `${at}.row`) }; case "relationship": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "relationship", row: parseRelationship(row0["row"], `${at}.row`) }; case "storageRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "storageRequirement", row: parseStorageRequirement(row0["row"], `${at}.row`) }; case "meetingRecord": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "meetingRecord", row: parseMeetingRecord(row0["row"], `${at}.row`) }; case "survey": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "survey", row: parseSurvey(row0["row"], `${at}.row`) }; case "deliveryConstraint": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "deliveryConstraint", row: parseDeliveryConstraint(row0["row"], `${at}.row`) }; case "constraintRecord": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "constraintRecord", row: parseConstraintRecord(row0["row"], `${at}.row`) }; case "complianceRecord": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "complianceRecord", row: parseComplianceRecord(row0["row"], `${at}.row`) }; case "serviceRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "serviceRequirement", row: parseServiceRequirement(row0["row"], `${at}.row`) }; case "equipment": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "equipment", row: parseEquipment(row0["row"], `${at}.row`) }; case "securityRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "securityRequirement", row: parseSecurityRequirement(row0["row"], `${at}.row`) }; case "collaborationRecord": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "collaborationRecord", row: parseCollaborationRecord(row0["row"], `${at}.row`) }; case "safetyRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "safetyRequirement", row: parseSafetyRequirement(row0["row"], `${at}.row`) }; case "userProfile": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "userProfile", row: parseUserProfile(row0["row"], `${at}.row`) }; case "humanFactorRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "humanFactorRequirement", row: parseHumanFactorRequirement(row0["row"], `${at}.row`) }; case "flexibilityRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "flexibilityRequirement", row: parseFlexibilityRequirement(row0["row"], `${at}.row`) }; case "wayfindingRequirement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "wayfindingRequirement", row: parseWayfindingRequirement(row0["row"], `${at}.row`) }; case "programElement": architectProgramSnapshotGuardClosed(row0, `${at}`, ["register", "row"]); return { register: "programElement", row: parseProgramElement(row0["row"], `${at}.row`) }; } })(architectProgramSnapshotGuardObject(value, `${at}`));
}

export type RelationshipKind = "contains" | "serves" | "supports" | "dependsOn" | "conflictsWith" | "equivalentTo" | "adjacentTo" | "feeds" | "receives" | "controls" | "monitors" | "functional" | "operational" | "organizational" | "user" | "service" | "information" | "access" | "security" | "supervision" | "communication" | "dependency" | "sequential" | "sharedResource";

export function parseRelationshipKind(value: unknown, at = "$"): RelationshipKind {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["contains", "serves", "supports", "dependsOn", "conflictsWith", "equivalentTo", "adjacentTo", "feeds", "receives", "controls", "monitors", "functional", "operational", "organizational", "user", "service", "information", "access", "security", "supervision", "communication", "dependency", "sequential", "sharedResource"] as const);
}

export type ReportKind = "executiveSummary" | "programOverview" | "stakeholderSummary" | "requirementsMatrix" | "adjacencyMatrix" | "gapAnalysis" | "riskRegister" | "decisionLog" | "validationSummary" | "recommendation" | "userSummary" | "functionalSummary" | "capacitySummary" | "workflowSummary" | "complianceSummary" | "costSummary" | "scheduleSummary" | "changeSummary" | "openIssueSummary" | "prioritySummary" | "scenarioSummary";

export function parseReportKind(value: unknown, at = "$"): ReportKind {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["executiveSummary", "programOverview", "stakeholderSummary", "requirementsMatrix", "adjacencyMatrix", "gapAnalysis", "riskRegister", "decisionLog", "validationSummary", "recommendation", "userSummary", "functionalSummary", "capacitySummary", "workflowSummary", "complianceSummary", "costSummary", "scheduleSummary", "changeSummary", "openIssueSummary", "prioritySummary", "scenarioSummary"] as const);
}

export type RequirementKind = "functional" | "spatial" | "performance" | "regulatory" | "operational" | "technical" | "aesthetic" | "sustainability";

export function parseRequirementKind(value: unknown, at = "$"): RequirementKind {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["functional", "spatial", "performance", "regulatory", "operational", "technical", "aesthetic", "sustainability"] as const);
}

export type RiskLevel = "negligible" | "low" | "medium" | "high" | "critical";

export function parseRiskLevel(value: unknown, at = "$"): RiskLevel {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["negligible", "low", "medium", "high", "critical"] as const);
}

export type SafetyDomain = "lifeSafety" | "occupationalHealth" | "fire" | "structural" | "electrical" | "chemical" | "radiation" | "ergonomics" | "biological" | "environmental";

export function parseSafetyDomain(value: unknown, at = "$"): SafetyDomain {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["lifeSafety", "occupationalHealth", "fire", "structural", "electrical", "chemical", "radiation", "ergonomics", "biological", "environmental"] as const);
}

export type SecurityControlKind = "accessControl" | "surveillance" | "perimeter" | "cyber" | "personnel" | "information" | "physical" | "procedural" | "screening" | "keyManagement";

export function parseSecurityControlKind(value: unknown, at = "$"): SecurityControlKind {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["accessControl", "surveillance", "perimeter", "cyber", "personnel", "information", "physical", "procedural", "screening", "keyManagement"] as const);
}

export type SeparationKind = "acoustic" | "visual" | "security" | "olfactory" | "thermal" | "fire" | "hygienic" | "circulation" | "operational" | "infectionControl";

export function parseSeparationKind(value: unknown, at = "$"): SeparationKind {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["acoustic", "visual", "security", "olfactory", "thermal", "fire", "hygienic", "circulation", "operational", "infectionControl"] as const);
}

export type StorageClass = "general" | "secure" | "climateControlled" | "hazardous" | "archive" | "mobile" | "fixed" | "shared" | "coldChain" | "flammable";

export function parseStorageClass(value: unknown, at = "$"): StorageClass {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["general", "secure", "climateControlled", "hazardous", "archive", "mobile", "fixed", "shared", "coldChain", "flammable"] as const);
}

export interface TaggedNote {
  readonly tag: string;
  readonly text: string;
}

export function parseTaggedNote(value: unknown, at = "$"): TaggedNote {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["tag", "text"]);
  return {
    tag: architectProgramSnapshotGuardString(row["tag"], `${at}.tag`),
    text: architectProgramSnapshotGuardString(row["text"], `${at}.text`),
  };
}

export interface TextField {
  readonly text: string;
  readonly format?: string;
}

export function parseTextField(value: unknown, at = "$"): TextField {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["text", "format"]);
  return {
    text: architectProgramSnapshotGuardString(row["text"], `${at}.text`),
    format: row["format"] === undefined ? undefined : architectProgramSnapshotGuardString(row["format"], `${at}.format`),
  };
}

export interface TimestampMeta {
  readonly created: string;
  readonly updated: string;
  readonly createdBy?: string;
  readonly updatedBy?: string;
}

export function parseTimestampMeta(value: unknown, at = "$"): TimestampMeta {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["created", "updated", "createdBy", "updatedBy"]);
  return {
    created: architectProgramSnapshotGuardString(row["created"], `${at}.created`),
    updated: architectProgramSnapshotGuardString(row["updated"], `${at}.updated`),
    createdBy: row["createdBy"] === undefined ? undefined : architectProgramSnapshotGuardString(row["createdBy"], `${at}.createdBy`),
    updatedBy: row["updatedBy"] === undefined ? undefined : architectProgramSnapshotGuardString(row["updatedBy"], `${at}.updatedBy`),
  };
}

export type TraceKind = "objectiveToRequirement" | "stakeholderToRequirement" | "userToActivity" | "activityToFunction" | "functionToProgramElement" | "requirementToDecision" | "requirementToRisk" | "requirementToStandard" | "requirementToValidation" | "requirementToApproval" | "requirementToChange" | "equipmentToActivity" | "processToResource" | "constraintToImpact" | "scenarioToDecision" | "issueToAction" | "actionToOwner" | "decisionToOutcome" | "versionToChange" | "fullAuditTrail";

export function parseTraceKind(value: unknown, at = "$"): TraceKind {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["objectiveToRequirement", "stakeholderToRequirement", "userToActivity", "activityToFunction", "functionToProgramElement", "requirementToDecision", "requirementToRisk", "requirementToStandard", "requirementToValidation", "requirementToApproval", "requirementToChange", "equipmentToActivity", "processToResource", "constraintToImpact", "scenarioToDecision", "issueToAction", "actionToOwner", "decisionToOutcome", "versionToChange", "fullAuditTrail"] as const);
}

export type Unsigned64Transport = number | string;

export function parseUnsigned64Transport(value: unknown, at = "$"): Unsigned64Transport {
  return ((input0: unknown) => { if (typeof input0 === "number") { try { return architectProgramSnapshotGuardInteger(input0, `${at}`, {"minimum": 0, "maximum": 9007199254740991}); } catch (error) { if (!(error instanceof architectProgramSnapshotGuardRefusal)) throw error; } } if (typeof input0 === "string") { try { return architectProgramSnapshotGuardString(input0, `${at}`, {"pattern": "^(0|[1-9][0-9]{0,19})$"}); } catch (error) { if (!(error instanceof architectProgramSnapshotGuardRefusal)) throw error; } } return architectProgramSnapshotGuardReject(`${at}`, "value matches no variant"); })(value);
}

export type UserCategory = "primary" | "secondary" | "occasional" | "service" | "visitor" | "staff" | "public";

export function parseUserCategory(value: unknown, at = "$"): UserCategory {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["primary", "secondary", "occasional", "service", "visitor", "staff", "public"] as const);
}

export type ValidationStatus = "pending" | "passed" | "failed" | "waived" | "deferred";

export function parseValidationStatus(value: unknown, at = "$"): ValidationStatus {
  return architectProgramSnapshotGuardMember(value, `${at}`, ["pending", "passed", "failed", "waived", "deferred"] as const);
}
