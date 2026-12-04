/** 🗂️ Program snapshot: the parsers of the governance record registers (risks to benchmarks). */
import { architectProgramSnapshotGuardArray, architectProgramSnapshotGuardBoolean, architectProgramSnapshotGuardClosed, architectProgramSnapshotGuardInteger, architectProgramSnapshotGuardObject, architectProgramSnapshotGuardString } from "../🛡️guard/🟦️.ts";
import { parseAnalysisKind, parseAuditAction, parseBinary64Transport, parseConflictKind, parseIssueSeverity, parseLifecycleStatus, parseOwnership, parsePriority, parseReportKind, parseRequirementKind, parseRiskLevel, parseTaggedNote, parseTextField, parseTimestampMeta, parseTraceKind, parseUnsigned64Transport, parseValidationStatus } from "../🧩️entities-shared/🟦️.ts";
import type { AnalysisKind, AuditAction, Binary64Transport, ConflictKind, IssueSeverity, LifecycleStatus, Ownership, Priority, ReportKind, RequirementKind, RiskLevel, TaggedNote, TextField, TimestampMeta, TraceKind, Unsigned64Transport, ValidationStatus } from "../🧩️entities-shared/🟦️.ts";

export interface AnalysisRecord {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly kind: AnalysisKind;
  readonly title: string;
  readonly parameters: readonly string[];
  readonly inputEntityIds: readonly string[];
  readonly outputSummary: TextField;
  readonly findings: readonly string[];
  readonly metrics: readonly string[];
  readonly charts: readonly string[];
  readonly runBy: string | null;
  readonly runAt: string | null;
  readonly durationMs: Unsigned64Transport | null;
  readonly toolVersion: string | null;
  readonly scenarioId: string | null;
  readonly reportId: string | null;
  readonly confidence: string | null;
  readonly limitations: readonly string[];
  readonly recommendations: readonly string[];
  readonly rawResultRef: string | null;
}

export function parseAnalysisRecord(value: unknown, at = "$"): AnalysisRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "kind", "title", "parameters", "inputEntityIds", "outputSummary", "findings", "metrics", "charts", "runBy", "runAt", "durationMs", "toolVersion", "scenarioId", "reportId", "confidence", "limitations", "recommendations", "rawResultRef"]);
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
    kind: parseAnalysisKind(row["kind"], `${at}.kind`),
    title: architectProgramSnapshotGuardString(row["title"], `${at}.title`),
    parameters: architectProgramSnapshotGuardArray(row["parameters"], `${at}.parameters`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.parameters[${index}]`)),
    inputEntityIds: architectProgramSnapshotGuardArray(row["inputEntityIds"], `${at}.inputEntityIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.inputEntityIds[${index}]`)),
    outputSummary: parseTextField(row["outputSummary"], `${at}.outputSummary`),
    findings: architectProgramSnapshotGuardArray(row["findings"], `${at}.findings`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.findings[${index}]`)),
    metrics: architectProgramSnapshotGuardArray(row["metrics"], `${at}.metrics`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.metrics[${index}]`)),
    charts: architectProgramSnapshotGuardArray(row["charts"], `${at}.charts`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.charts[${index}]`)),
    runBy: (row["runBy"] === null ? null : architectProgramSnapshotGuardString(row["runBy"], `${at}.runBy`)),
    runAt: (row["runAt"] === null ? null : architectProgramSnapshotGuardString(row["runAt"], `${at}.runAt`)),
    durationMs: (row["durationMs"] === null ? null : parseUnsigned64Transport(row["durationMs"], `${at}.durationMs`)),
    toolVersion: (row["toolVersion"] === null ? null : architectProgramSnapshotGuardString(row["toolVersion"], `${at}.toolVersion`)),
    scenarioId: (row["scenarioId"] === null ? null : architectProgramSnapshotGuardString(row["scenarioId"], `${at}.scenarioId`)),
    reportId: (row["reportId"] === null ? null : architectProgramSnapshotGuardString(row["reportId"], `${at}.reportId`)),
    confidence: (row["confidence"] === null ? null : architectProgramSnapshotGuardString(row["confidence"], `${at}.confidence`)),
    limitations: architectProgramSnapshotGuardArray(row["limitations"], `${at}.limitations`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.limitations[${index}]`)),
    recommendations: architectProgramSnapshotGuardArray(row["recommendations"], `${at}.recommendations`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.recommendations[${index}]`)),
    rawResultRef: (row["rawResultRef"] === null ? null : architectProgramSnapshotGuardString(row["rawResultRef"], `${at}.rawResultRef`)),
  };
}

export interface ApprovalRecord {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly approvalType: string;
  readonly subjectId: string;
  readonly approverIds: readonly string[];
  readonly approvalDate: string | null;
  readonly conditions: readonly string[];
  readonly approvalStatus: LifecycleStatus;
  readonly expiryDate: string | null;
  readonly delegationChain: readonly string[];
  readonly evidenceRefs: readonly string[];
  readonly relatedDecisionId: string | null;
  readonly relatedChangeId: string | null;
  readonly authorityBasis: readonly string[];
  readonly signatureMethod: string | null;
  readonly rejectionReason: TextField | null;
  readonly resubmissionDate: string | null;
  readonly notificationList: readonly string[];
  readonly workflowStep: string | null;
  readonly version: string | null;
  readonly auditTrailRef: string | null;
}

export function parseApprovalRecord(value: unknown, at = "$"): ApprovalRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "approvalType", "subjectId", "approverIds", "approvalDate", "conditions", "approvalStatus", "expiryDate", "delegationChain", "evidenceRefs", "relatedDecisionId", "relatedChangeId", "authorityBasis", "signatureMethod", "rejectionReason", "resubmissionDate", "notificationList", "workflowStep", "version", "auditTrailRef"]);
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
    approvalType: architectProgramSnapshotGuardString(row["approvalType"], `${at}.approvalType`),
    subjectId: architectProgramSnapshotGuardString(row["subjectId"], `${at}.subjectId`),
    approverIds: architectProgramSnapshotGuardArray(row["approverIds"], `${at}.approverIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.approverIds[${index}]`)),
    approvalDate: (row["approvalDate"] === null ? null : architectProgramSnapshotGuardString(row["approvalDate"], `${at}.approvalDate`)),
    conditions: architectProgramSnapshotGuardArray(row["conditions"], `${at}.conditions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.conditions[${index}]`)),
    approvalStatus: parseLifecycleStatus(row["approvalStatus"], `${at}.approvalStatus`),
    expiryDate: (row["expiryDate"] === null ? null : architectProgramSnapshotGuardString(row["expiryDate"], `${at}.expiryDate`)),
    delegationChain: architectProgramSnapshotGuardArray(row["delegationChain"], `${at}.delegationChain`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.delegationChain[${index}]`)),
    evidenceRefs: architectProgramSnapshotGuardArray(row["evidenceRefs"], `${at}.evidenceRefs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.evidenceRefs[${index}]`)),
    relatedDecisionId: (row["relatedDecisionId"] === null ? null : architectProgramSnapshotGuardString(row["relatedDecisionId"], `${at}.relatedDecisionId`)),
    relatedChangeId: (row["relatedChangeId"] === null ? null : architectProgramSnapshotGuardString(row["relatedChangeId"], `${at}.relatedChangeId`)),
    authorityBasis: architectProgramSnapshotGuardArray(row["authorityBasis"], `${at}.authorityBasis`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.authorityBasis[${index}]`)),
    signatureMethod: (row["signatureMethod"] === null ? null : architectProgramSnapshotGuardString(row["signatureMethod"], `${at}.signatureMethod`)),
    rejectionReason: (row["rejectionReason"] === null ? null : parseTextField(row["rejectionReason"], `${at}.rejectionReason`)),
    resubmissionDate: (row["resubmissionDate"] === null ? null : architectProgramSnapshotGuardString(row["resubmissionDate"], `${at}.resubmissionDate`)),
    notificationList: architectProgramSnapshotGuardArray(row["notificationList"], `${at}.notificationList`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.notificationList[${index}]`)),
    workflowStep: (row["workflowStep"] === null ? null : architectProgramSnapshotGuardString(row["workflowStep"], `${at}.workflowStep`)),
    version: (row["version"] === null ? null : architectProgramSnapshotGuardString(row["version"], `${at}.version`)),
    auditTrailRef: (row["auditTrailRef"] === null ? null : architectProgramSnapshotGuardString(row["auditTrailRef"], `${at}.auditTrailRef`)),
  };
}

export interface ArtifactRecord {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly documentType: string;
  readonly title: string;
  readonly version: string;
  readonly fileRef: string | null;
  readonly format: string | null;
  readonly authorIds: readonly string[];
  readonly reviewerIds: readonly string[];
  readonly approverIds: readonly string[];
  readonly issueDate: string | null;
  readonly revisionDate: string | null;
  readonly distributionList: readonly string[];
  readonly relatedEntityIds: readonly string[];
  readonly classification: string | null;
  readonly retentionPeriod: string | null;
  readonly accessControls: readonly string[];
  readonly supersedes: string | null;
  readonly documentStatus: LifecycleStatus;
  readonly checksum: string | null;
  readonly sourceSystem: string | null;
}

export function parseArtifactRecord(value: unknown, at = "$"): ArtifactRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "documentType", "title", "version", "fileRef", "format", "authorIds", "reviewerIds", "approverIds", "issueDate", "revisionDate", "distributionList", "relatedEntityIds", "classification", "retentionPeriod", "accessControls", "supersedes", "documentStatus", "checksum", "sourceSystem"]);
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
    documentType: architectProgramSnapshotGuardString(row["documentType"], `${at}.documentType`),
    title: architectProgramSnapshotGuardString(row["title"], `${at}.title`),
    version: architectProgramSnapshotGuardString(row["version"], `${at}.version`),
    fileRef: (row["fileRef"] === null ? null : architectProgramSnapshotGuardString(row["fileRef"], `${at}.fileRef`)),
    format: (row["format"] === null ? null : architectProgramSnapshotGuardString(row["format"], `${at}.format`)),
    authorIds: architectProgramSnapshotGuardArray(row["authorIds"], `${at}.authorIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.authorIds[${index}]`)),
    reviewerIds: architectProgramSnapshotGuardArray(row["reviewerIds"], `${at}.reviewerIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.reviewerIds[${index}]`)),
    approverIds: architectProgramSnapshotGuardArray(row["approverIds"], `${at}.approverIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.approverIds[${index}]`)),
    issueDate: (row["issueDate"] === null ? null : architectProgramSnapshotGuardString(row["issueDate"], `${at}.issueDate`)),
    revisionDate: (row["revisionDate"] === null ? null : architectProgramSnapshotGuardString(row["revisionDate"], `${at}.revisionDate`)),
    distributionList: architectProgramSnapshotGuardArray(row["distributionList"], `${at}.distributionList`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.distributionList[${index}]`)),
    relatedEntityIds: architectProgramSnapshotGuardArray(row["relatedEntityIds"], `${at}.relatedEntityIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedEntityIds[${index}]`)),
    classification: (row["classification"] === null ? null : architectProgramSnapshotGuardString(row["classification"], `${at}.classification`)),
    retentionPeriod: (row["retentionPeriod"] === null ? null : architectProgramSnapshotGuardString(row["retentionPeriod"], `${at}.retentionPeriod`)),
    accessControls: architectProgramSnapshotGuardArray(row["accessControls"], `${at}.accessControls`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.accessControls[${index}]`)),
    supersedes: (row["supersedes"] === null ? null : architectProgramSnapshotGuardString(row["supersedes"], `${at}.supersedes`)),
    documentStatus: parseLifecycleStatus(row["documentStatus"], `${at}.documentStatus`),
    checksum: (row["checksum"] === null ? null : architectProgramSnapshotGuardString(row["checksum"], `${at}.checksum`)),
    sourceSystem: (row["sourceSystem"] === null ? null : architectProgramSnapshotGuardString(row["sourceSystem"], `${at}.sourceSystem`)),
  };
}

export interface Assumption {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly statement: TextField;
  readonly basis: TextField | null;
  readonly confidenceLevel: string | null;
  readonly impactIfFalse: TextField | null;
  readonly relatedEntityIds: readonly string[];
  readonly validationStatus: ValidationStatus;
  readonly validatedBy: string | null;
  readonly validationDate: string | null;
  readonly ownerId: string | null;
  readonly reviewCycle: string | null;
  readonly source: string | null;
  readonly category: string | null;
  readonly dependencies: readonly string[];
  readonly mitigation: readonly string[];
  readonly linkedRequirementIds: readonly string[];
  readonly linkedRiskIds: readonly string[];
  readonly expirationDate: string | null;
  readonly statusNotes: readonly TaggedNote[];
  readonly artifactRefs: readonly string[];
}

export function parseAssumption(value: unknown, at = "$"): Assumption {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "statement", "basis", "confidenceLevel", "impactIfFalse", "relatedEntityIds", "validationStatus", "validatedBy", "validationDate", "ownerId", "reviewCycle", "source", "category", "dependencies", "mitigation", "linkedRequirementIds", "linkedRiskIds", "expirationDate", "statusNotes", "artifactRefs"]);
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
    statement: parseTextField(row["statement"], `${at}.statement`),
    basis: (row["basis"] === null ? null : parseTextField(row["basis"], `${at}.basis`)),
    confidenceLevel: (row["confidenceLevel"] === null ? null : architectProgramSnapshotGuardString(row["confidenceLevel"], `${at}.confidenceLevel`)),
    impactIfFalse: (row["impactIfFalse"] === null ? null : parseTextField(row["impactIfFalse"], `${at}.impactIfFalse`)),
    relatedEntityIds: architectProgramSnapshotGuardArray(row["relatedEntityIds"], `${at}.relatedEntityIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedEntityIds[${index}]`)),
    validationStatus: parseValidationStatus(row["validationStatus"], `${at}.validationStatus`),
    validatedBy: (row["validatedBy"] === null ? null : architectProgramSnapshotGuardString(row["validatedBy"], `${at}.validatedBy`)),
    validationDate: (row["validationDate"] === null ? null : architectProgramSnapshotGuardString(row["validationDate"], `${at}.validationDate`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    reviewCycle: (row["reviewCycle"] === null ? null : architectProgramSnapshotGuardString(row["reviewCycle"], `${at}.reviewCycle`)),
    source: (row["source"] === null ? null : architectProgramSnapshotGuardString(row["source"], `${at}.source`)),
    category: (row["category"] === null ? null : architectProgramSnapshotGuardString(row["category"], `${at}.category`)),
    dependencies: architectProgramSnapshotGuardArray(row["dependencies"], `${at}.dependencies`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.dependencies[${index}]`)),
    mitigation: architectProgramSnapshotGuardArray(row["mitigation"], `${at}.mitigation`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.mitigation[${index}]`)),
    linkedRequirementIds: architectProgramSnapshotGuardArray(row["linkedRequirementIds"], `${at}.linkedRequirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.linkedRequirementIds[${index}]`)),
    linkedRiskIds: architectProgramSnapshotGuardArray(row["linkedRiskIds"], `${at}.linkedRiskIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.linkedRiskIds[${index}]`)),
    expirationDate: (row["expirationDate"] === null ? null : architectProgramSnapshotGuardString(row["expirationDate"], `${at}.expirationDate`)),
    statusNotes: architectProgramSnapshotGuardArray(row["statusNotes"], `${at}.statusNotes`).map((item, index) => parseTaggedNote(item, `${at}.statusNotes[${index}]`)),
    artifactRefs: architectProgramSnapshotGuardArray(row["artifactRefs"], `${at}.artifactRefs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.artifactRefs[${index}]`)),
  };
}

export interface AuditEvent {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly action: AuditAction;
  readonly actorId: string | null;
  readonly subjectId: string;
  readonly subjectKind: string;
  readonly timestamp: string;
  readonly details: TextField;
  readonly beforeState: string | null;
  readonly afterState: string | null;
  readonly ipAddress: string | null;
  readonly client: string | null;
  readonly sessionId: string | null;
  readonly changeRecordId: string | null;
  readonly traceLink: TraceLink | null;
  readonly success: boolean;
  readonly errorMessage: string | null;
  readonly correlationId: string | null;
  readonly complianceTags: readonly string[];
  readonly retentionUntil: string | null;
}

export function parseAuditEvent(value: unknown, at = "$"): AuditEvent {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "action", "actorId", "subjectId", "subjectKind", "timestamp", "details", "beforeState", "afterState", "ipAddress", "client", "sessionId", "changeRecordId", "traceLink", "success", "errorMessage", "correlationId", "complianceTags", "retentionUntil"]);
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
    action: parseAuditAction(row["action"], `${at}.action`),
    actorId: (row["actorId"] === null ? null : architectProgramSnapshotGuardString(row["actorId"], `${at}.actorId`)),
    subjectId: architectProgramSnapshotGuardString(row["subjectId"], `${at}.subjectId`),
    subjectKind: architectProgramSnapshotGuardString(row["subjectKind"], `${at}.subjectKind`),
    timestamp: architectProgramSnapshotGuardString(row["timestamp"], `${at}.timestamp`),
    details: parseTextField(row["details"], `${at}.details`),
    beforeState: (row["beforeState"] === null ? null : architectProgramSnapshotGuardString(row["beforeState"], `${at}.beforeState`)),
    afterState: (row["afterState"] === null ? null : architectProgramSnapshotGuardString(row["afterState"], `${at}.afterState`)),
    ipAddress: (row["ipAddress"] === null ? null : architectProgramSnapshotGuardString(row["ipAddress"], `${at}.ipAddress`)),
    client: (row["client"] === null ? null : architectProgramSnapshotGuardString(row["client"], `${at}.client`)),
    sessionId: (row["sessionId"] === null ? null : architectProgramSnapshotGuardString(row["sessionId"], `${at}.sessionId`)),
    changeRecordId: (row["changeRecordId"] === null ? null : architectProgramSnapshotGuardString(row["changeRecordId"], `${at}.changeRecordId`)),
    traceLink: (row["traceLink"] === null ? null : parseTraceLink(row["traceLink"], `${at}.traceLink`)),
    success: architectProgramSnapshotGuardBoolean(row["success"], `${at}.success`),
    errorMessage: (row["errorMessage"] === null ? null : architectProgramSnapshotGuardString(row["errorMessage"], `${at}.errorMessage`)),
    correlationId: (row["correlationId"] === null ? null : architectProgramSnapshotGuardString(row["correlationId"], `${at}.correlationId`)),
    complianceTags: architectProgramSnapshotGuardArray(row["complianceTags"], `${at}.complianceTags`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.complianceTags[${index}]`)),
    retentionUntil: (row["retentionUntil"] === null ? null : architectProgramSnapshotGuardString(row["retentionUntil"], `${at}.retentionUntil`)),
  };
}

export interface BenchmarkRecord {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly benchmarkName: string;
  readonly sector: string;
  readonly metric: string;
  readonly value: Binary64Transport;
  readonly unit: string;
  readonly sampleSize: number | null;
  readonly source: string | null;
  readonly collectionYear: number | null;
  readonly geography: string | null;
  readonly buildingType: string | null;
  readonly confidence: string | null;
  readonly methodology: string | null;
  readonly applicableElementKinds: readonly string[];
  readonly relatedRequirementIds: readonly string[];
  readonly comparisonNotes: readonly string[];
  readonly limitations: readonly string[];
  readonly license: string | null;
  readonly knowledgeId: string | null;
  readonly lastVerified: string | null;
}

export function parseBenchmarkRecord(value: unknown, at = "$"): BenchmarkRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "benchmarkName", "sector", "metric", "value", "unit", "sampleSize", "source", "collectionYear", "geography", "buildingType", "confidence", "methodology", "applicableElementKinds", "relatedRequirementIds", "comparisonNotes", "limitations", "license", "knowledgeId", "lastVerified"]);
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
    benchmarkName: architectProgramSnapshotGuardString(row["benchmarkName"], `${at}.benchmarkName`),
    sector: architectProgramSnapshotGuardString(row["sector"], `${at}.sector`),
    metric: architectProgramSnapshotGuardString(row["metric"], `${at}.metric`),
    value: parseBinary64Transport(row["value"], `${at}.value`),
    unit: architectProgramSnapshotGuardString(row["unit"], `${at}.unit`),
    sampleSize: (row["sampleSize"] === null ? null : architectProgramSnapshotGuardInteger(row["sampleSize"], `${at}.sampleSize`, {"minimum": 0, "maximum": 4294967295})),
    source: (row["source"] === null ? null : architectProgramSnapshotGuardString(row["source"], `${at}.source`)),
    collectionYear: (row["collectionYear"] === null ? null : architectProgramSnapshotGuardInteger(row["collectionYear"], `${at}.collectionYear`, {"minimum": 0, "maximum": 4294967295})),
    geography: (row["geography"] === null ? null : architectProgramSnapshotGuardString(row["geography"], `${at}.geography`)),
    buildingType: (row["buildingType"] === null ? null : architectProgramSnapshotGuardString(row["buildingType"], `${at}.buildingType`)),
    confidence: (row["confidence"] === null ? null : architectProgramSnapshotGuardString(row["confidence"], `${at}.confidence`)),
    methodology: (row["methodology"] === null ? null : architectProgramSnapshotGuardString(row["methodology"], `${at}.methodology`)),
    applicableElementKinds: architectProgramSnapshotGuardArray(row["applicableElementKinds"], `${at}.applicableElementKinds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.applicableElementKinds[${index}]`)),
    relatedRequirementIds: architectProgramSnapshotGuardArray(row["relatedRequirementIds"], `${at}.relatedRequirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedRequirementIds[${index}]`)),
    comparisonNotes: architectProgramSnapshotGuardArray(row["comparisonNotes"], `${at}.comparisonNotes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.comparisonNotes[${index}]`)),
    limitations: architectProgramSnapshotGuardArray(row["limitations"], `${at}.limitations`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.limitations[${index}]`)),
    license: (row["license"] === null ? null : architectProgramSnapshotGuardString(row["license"], `${at}.license`)),
    knowledgeId: (row["knowledgeId"] === null ? null : architectProgramSnapshotGuardString(row["knowledgeId"], `${at}.knowledgeId`)),
    lastVerified: (row["lastVerified"] === null ? null : architectProgramSnapshotGuardString(row["lastVerified"], `${at}.lastVerified`)),
  };
}

export interface ChangeRecord {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly changeType: string;
  readonly summary: TextField;
  readonly reason: TextField;
  readonly requestedBy: string | null;
  readonly approvedBy: string | null;
  readonly changeDate: string | null;
  readonly effectiveDate: string | null;
  readonly impactedEntityIds: readonly string[];
  readonly beforeSnapshot: string | null;
  readonly afterSnapshot: string | null;
  readonly costImpact: Binary64Transport | null;
  readonly scheduleImpact: string | null;
  readonly riskImpact: readonly string[];
  readonly approvalStatus: ValidationStatus;
  readonly rollbackPlan: readonly string[];
  readonly communicationPlan: readonly string[];
  readonly versionFrom: string | null;
  readonly versionTo: string | null;
  readonly auditEventIds: readonly string[];
}

export function parseChangeRecord(value: unknown, at = "$"): ChangeRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "changeType", "summary", "reason", "requestedBy", "approvedBy", "changeDate", "effectiveDate", "impactedEntityIds", "beforeSnapshot", "afterSnapshot", "costImpact", "scheduleImpact", "riskImpact", "approvalStatus", "rollbackPlan", "communicationPlan", "versionFrom", "versionTo", "auditEventIds"]);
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
    changeType: architectProgramSnapshotGuardString(row["changeType"], `${at}.changeType`),
    summary: parseTextField(row["summary"], `${at}.summary`),
    reason: parseTextField(row["reason"], `${at}.reason`),
    requestedBy: (row["requestedBy"] === null ? null : architectProgramSnapshotGuardString(row["requestedBy"], `${at}.requestedBy`)),
    approvedBy: (row["approvedBy"] === null ? null : architectProgramSnapshotGuardString(row["approvedBy"], `${at}.approvedBy`)),
    changeDate: (row["changeDate"] === null ? null : architectProgramSnapshotGuardString(row["changeDate"], `${at}.changeDate`)),
    effectiveDate: (row["effectiveDate"] === null ? null : architectProgramSnapshotGuardString(row["effectiveDate"], `${at}.effectiveDate`)),
    impactedEntityIds: architectProgramSnapshotGuardArray(row["impactedEntityIds"], `${at}.impactedEntityIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.impactedEntityIds[${index}]`)),
    beforeSnapshot: (row["beforeSnapshot"] === null ? null : architectProgramSnapshotGuardString(row["beforeSnapshot"], `${at}.beforeSnapshot`)),
    afterSnapshot: (row["afterSnapshot"] === null ? null : architectProgramSnapshotGuardString(row["afterSnapshot"], `${at}.afterSnapshot`)),
    costImpact: (row["costImpact"] === null ? null : parseBinary64Transport(row["costImpact"], `${at}.costImpact`)),
    scheduleImpact: (row["scheduleImpact"] === null ? null : architectProgramSnapshotGuardString(row["scheduleImpact"], `${at}.scheduleImpact`)),
    riskImpact: architectProgramSnapshotGuardArray(row["riskImpact"], `${at}.riskImpact`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.riskImpact[${index}]`)),
    approvalStatus: parseValidationStatus(row["approvalStatus"], `${at}.approvalStatus`),
    rollbackPlan: architectProgramSnapshotGuardArray(row["rollbackPlan"], `${at}.rollbackPlan`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.rollbackPlan[${index}]`)),
    communicationPlan: architectProgramSnapshotGuardArray(row["communicationPlan"], `${at}.communicationPlan`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.communicationPlan[${index}]`)),
    versionFrom: (row["versionFrom"] === null ? null : architectProgramSnapshotGuardString(row["versionFrom"], `${at}.versionFrom`)),
    versionTo: (row["versionTo"] === null ? null : architectProgramSnapshotGuardString(row["versionTo"], `${at}.versionTo`)),
    auditEventIds: architectProgramSnapshotGuardArray(row["auditEventIds"], `${at}.auditEventIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.auditEventIds[${index}]`)),
  };
}

export interface CollaborationRecord {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly sessionType: string;
  readonly title: string;
  readonly participants: readonly string[];
  readonly facilitatorId: string | null;
  readonly startTime: string | null;
  readonly endTime: string | null;
  readonly location: string | null;
  readonly agenda: readonly string[];
  readonly outcomes: readonly string[];
  readonly actionItems: readonly string[];
  readonly decisionIds: readonly string[];
  readonly issueIds: readonly string[];
  readonly documentIds: readonly string[];
  readonly recordingRef: string | null;
  readonly feedback: readonly TaggedNote[];
  readonly followUpDate: string | null;
  readonly workshopId: string | null;
  readonly surveyId: string | null;
}

export function parseCollaborationRecord(value: unknown, at = "$"): CollaborationRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "sessionType", "title", "participants", "facilitatorId", "startTime", "endTime", "location", "agenda", "outcomes", "actionItems", "decisionIds", "issueIds", "documentIds", "recordingRef", "feedback", "followUpDate", "workshopId", "surveyId"]);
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
    sessionType: architectProgramSnapshotGuardString(row["sessionType"], `${at}.sessionType`),
    title: architectProgramSnapshotGuardString(row["title"], `${at}.title`),
    participants: architectProgramSnapshotGuardArray(row["participants"], `${at}.participants`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.participants[${index}]`)),
    facilitatorId: (row["facilitatorId"] === null ? null : architectProgramSnapshotGuardString(row["facilitatorId"], `${at}.facilitatorId`)),
    startTime: (row["startTime"] === null ? null : architectProgramSnapshotGuardString(row["startTime"], `${at}.startTime`)),
    endTime: (row["endTime"] === null ? null : architectProgramSnapshotGuardString(row["endTime"], `${at}.endTime`)),
    location: (row["location"] === null ? null : architectProgramSnapshotGuardString(row["location"], `${at}.location`)),
    agenda: architectProgramSnapshotGuardArray(row["agenda"], `${at}.agenda`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.agenda[${index}]`)),
    outcomes: architectProgramSnapshotGuardArray(row["outcomes"], `${at}.outcomes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.outcomes[${index}]`)),
    actionItems: architectProgramSnapshotGuardArray(row["actionItems"], `${at}.actionItems`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.actionItems[${index}]`)),
    decisionIds: architectProgramSnapshotGuardArray(row["decisionIds"], `${at}.decisionIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.decisionIds[${index}]`)),
    issueIds: architectProgramSnapshotGuardArray(row["issueIds"], `${at}.issueIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.issueIds[${index}]`)),
    documentIds: architectProgramSnapshotGuardArray(row["documentIds"], `${at}.documentIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.documentIds[${index}]`)),
    recordingRef: (row["recordingRef"] === null ? null : architectProgramSnapshotGuardString(row["recordingRef"], `${at}.recordingRef`)),
    feedback: architectProgramSnapshotGuardArray(row["feedback"], `${at}.feedback`).map((item, index) => parseTaggedNote(item, `${at}.feedback[${index}]`)),
    followUpDate: (row["followUpDate"] === null ? null : architectProgramSnapshotGuardString(row["followUpDate"], `${at}.followUpDate`)),
    workshopId: (row["workshopId"] === null ? null : architectProgramSnapshotGuardString(row["workshopId"], `${at}.workshopId`)),
    surveyId: (row["surveyId"] === null ? null : architectProgramSnapshotGuardString(row["surveyId"], `${at}.surveyId`)),
  };
}

export interface ComplianceRecord {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly standardRef: string;
  readonly obligation: TextField;
  readonly complianceStatus: ValidationStatus;
  readonly evidenceRefs: readonly string[];
  readonly auditorId: string | null;
  readonly auditDate: string | null;
  readonly nextReview: string | null;
  readonly affectedEntityIds: readonly string[];
  readonly gapAnalysis: readonly string[];
  readonly remediationPlan: readonly string[];
  readonly ownerId: string | null;
  readonly severity: RiskLevel;
  readonly regulatoryBody: string | null;
  readonly certificationTarget: string | null;
  readonly waiverStatus: string | null;
  readonly relatedRequirementIds: readonly string[];
  readonly monitoringMethod: string | null;
  readonly reportingFrequency: string | null;
  readonly penalties: readonly string[];
  readonly correctiveActions: readonly string[];
  readonly artifactRefs: readonly string[];
}

export function parseComplianceRecord(value: unknown, at = "$"): ComplianceRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "standardRef", "obligation", "complianceStatus", "evidenceRefs", "auditorId", "auditDate", "nextReview", "affectedEntityIds", "gapAnalysis", "remediationPlan", "ownerId", "severity", "regulatoryBody", "certificationTarget", "waiverStatus", "relatedRequirementIds", "monitoringMethod", "reportingFrequency", "penalties", "correctiveActions", "artifactRefs"]);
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
    standardRef: architectProgramSnapshotGuardString(row["standardRef"], `${at}.standardRef`),
    obligation: parseTextField(row["obligation"], `${at}.obligation`),
    complianceStatus: parseValidationStatus(row["complianceStatus"], `${at}.complianceStatus`),
    evidenceRefs: architectProgramSnapshotGuardArray(row["evidenceRefs"], `${at}.evidenceRefs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.evidenceRefs[${index}]`)),
    auditorId: (row["auditorId"] === null ? null : architectProgramSnapshotGuardString(row["auditorId"], `${at}.auditorId`)),
    auditDate: (row["auditDate"] === null ? null : architectProgramSnapshotGuardString(row["auditDate"], `${at}.auditDate`)),
    nextReview: (row["nextReview"] === null ? null : architectProgramSnapshotGuardString(row["nextReview"], `${at}.nextReview`)),
    affectedEntityIds: architectProgramSnapshotGuardArray(row["affectedEntityIds"], `${at}.affectedEntityIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.affectedEntityIds[${index}]`)),
    gapAnalysis: architectProgramSnapshotGuardArray(row["gapAnalysis"], `${at}.gapAnalysis`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.gapAnalysis[${index}]`)),
    remediationPlan: architectProgramSnapshotGuardArray(row["remediationPlan"], `${at}.remediationPlan`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.remediationPlan[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    severity: parseRiskLevel(row["severity"], `${at}.severity`),
    regulatoryBody: (row["regulatoryBody"] === null ? null : architectProgramSnapshotGuardString(row["regulatoryBody"], `${at}.regulatoryBody`)),
    certificationTarget: (row["certificationTarget"] === null ? null : architectProgramSnapshotGuardString(row["certificationTarget"], `${at}.certificationTarget`)),
    waiverStatus: (row["waiverStatus"] === null ? null : architectProgramSnapshotGuardString(row["waiverStatus"], `${at}.waiverStatus`)),
    relatedRequirementIds: architectProgramSnapshotGuardArray(row["relatedRequirementIds"], `${at}.relatedRequirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedRequirementIds[${index}]`)),
    monitoringMethod: (row["monitoringMethod"] === null ? null : architectProgramSnapshotGuardString(row["monitoringMethod"], `${at}.monitoringMethod`)),
    reportingFrequency: (row["reportingFrequency"] === null ? null : architectProgramSnapshotGuardString(row["reportingFrequency"], `${at}.reportingFrequency`)),
    penalties: architectProgramSnapshotGuardArray(row["penalties"], `${at}.penalties`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.penalties[${index}]`)),
    correctiveActions: architectProgramSnapshotGuardArray(row["correctiveActions"], `${at}.correctiveActions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.correctiveActions[${index}]`)),
    artifactRefs: architectProgramSnapshotGuardArray(row["artifactRefs"], `${at}.artifactRefs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.artifactRefs[${index}]`)),
  };
}

export interface Conflict {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly kind: ConflictKind;
  readonly summary: TextField;
  readonly entityAId: string;
  readonly entityBId: string;
  readonly severity: IssueSeverity;
  readonly detectedBy: string | null;
  readonly detectionDate: string | null;
  readonly tradeOffOptions: readonly string[];
  readonly recommendedResolution: TextField | null;
  readonly decisionId: string | null;
  readonly stakeholderIds: readonly string[];
  readonly requirementIds: readonly string[];
  readonly costImpact: Binary64Transport | null;
  readonly scheduleImpact: string | null;
  readonly qualityImpact: readonly string[];
  readonly resolutionStatus: ValidationStatus;
  readonly ownerId: string | null;
  readonly escalationLevel: string | null;
  readonly relatedRiskIds: readonly string[];
}

export function parseConflict(value: unknown, at = "$"): Conflict {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "kind", "summary", "entityAId", "entityBId", "severity", "detectedBy", "detectionDate", "tradeOffOptions", "recommendedResolution", "decisionId", "stakeholderIds", "requirementIds", "costImpact", "scheduleImpact", "qualityImpact", "resolutionStatus", "ownerId", "escalationLevel", "relatedRiskIds"]);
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
    kind: parseConflictKind(row["kind"], `${at}.kind`),
    summary: parseTextField(row["summary"], `${at}.summary`),
    entityAId: architectProgramSnapshotGuardString(row["entityAId"], `${at}.entityAId`),
    entityBId: architectProgramSnapshotGuardString(row["entityBId"], `${at}.entityBId`),
    severity: parseIssueSeverity(row["severity"], `${at}.severity`),
    detectedBy: (row["detectedBy"] === null ? null : architectProgramSnapshotGuardString(row["detectedBy"], `${at}.detectedBy`)),
    detectionDate: (row["detectionDate"] === null ? null : architectProgramSnapshotGuardString(row["detectionDate"], `${at}.detectionDate`)),
    tradeOffOptions: architectProgramSnapshotGuardArray(row["tradeOffOptions"], `${at}.tradeOffOptions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tradeOffOptions[${index}]`)),
    recommendedResolution: (row["recommendedResolution"] === null ? null : parseTextField(row["recommendedResolution"], `${at}.recommendedResolution`)),
    decisionId: (row["decisionId"] === null ? null : architectProgramSnapshotGuardString(row["decisionId"], `${at}.decisionId`)),
    stakeholderIds: architectProgramSnapshotGuardArray(row["stakeholderIds"], `${at}.stakeholderIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.stakeholderIds[${index}]`)),
    requirementIds: architectProgramSnapshotGuardArray(row["requirementIds"], `${at}.requirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.requirementIds[${index}]`)),
    costImpact: (row["costImpact"] === null ? null : parseBinary64Transport(row["costImpact"], `${at}.costImpact`)),
    scheduleImpact: (row["scheduleImpact"] === null ? null : architectProgramSnapshotGuardString(row["scheduleImpact"], `${at}.scheduleImpact`)),
    qualityImpact: architectProgramSnapshotGuardArray(row["qualityImpact"], `${at}.qualityImpact`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.qualityImpact[${index}]`)),
    resolutionStatus: parseValidationStatus(row["resolutionStatus"], `${at}.resolutionStatus`),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    escalationLevel: (row["escalationLevel"] === null ? null : architectProgramSnapshotGuardString(row["escalationLevel"], `${at}.escalationLevel`)),
    relatedRiskIds: architectProgramSnapshotGuardArray(row["relatedRiskIds"], `${at}.relatedRiskIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedRiskIds[${index}]`)),
  };
}

export interface ConstraintRecord {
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
  readonly summary: TextField;
  readonly severity: RiskLevel;
  readonly affectedEntityIds: readonly string[];
  readonly source: string | null;
  readonly regulatoryBasis: readonly string[];
  readonly mitigationOptions: readonly string[];
  readonly ownerId: string | null;
  readonly effectiveDate: string | null;
  readonly expiryDate: string | null;
  readonly waiverStatus: string | null;
  readonly waiverApprover: string | null;
  readonly impactAssessment: TextField | null;
  readonly resolutionPlan: readonly string[];
  readonly relatedRequirementIds: readonly string[];
  readonly relatedDecisionIds: readonly string[];
  readonly monitoringFrequency: string | null;
  readonly complianceStatus: ValidationStatus;
  readonly exceptions: readonly string[];
  readonly traceLinks: readonly TraceLink[];
  readonly escalationContactId: string | null;
}

export function parseConstraintRecord(value: unknown, at = "$"): ConstraintRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "constraintType", "summary", "severity", "affectedEntityIds", "source", "regulatoryBasis", "mitigationOptions", "ownerId", "effectiveDate", "expiryDate", "waiverStatus", "waiverApprover", "impactAssessment", "resolutionPlan", "relatedRequirementIds", "relatedDecisionIds", "monitoringFrequency", "complianceStatus", "exceptions", "traceLinks", "escalationContactId"]);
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
    summary: parseTextField(row["summary"], `${at}.summary`),
    severity: parseRiskLevel(row["severity"], `${at}.severity`),
    affectedEntityIds: architectProgramSnapshotGuardArray(row["affectedEntityIds"], `${at}.affectedEntityIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.affectedEntityIds[${index}]`)),
    source: (row["source"] === null ? null : architectProgramSnapshotGuardString(row["source"], `${at}.source`)),
    regulatoryBasis: architectProgramSnapshotGuardArray(row["regulatoryBasis"], `${at}.regulatoryBasis`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.regulatoryBasis[${index}]`)),
    mitigationOptions: architectProgramSnapshotGuardArray(row["mitigationOptions"], `${at}.mitigationOptions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.mitigationOptions[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    effectiveDate: (row["effectiveDate"] === null ? null : architectProgramSnapshotGuardString(row["effectiveDate"], `${at}.effectiveDate`)),
    expiryDate: (row["expiryDate"] === null ? null : architectProgramSnapshotGuardString(row["expiryDate"], `${at}.expiryDate`)),
    waiverStatus: (row["waiverStatus"] === null ? null : architectProgramSnapshotGuardString(row["waiverStatus"], `${at}.waiverStatus`)),
    waiverApprover: (row["waiverApprover"] === null ? null : architectProgramSnapshotGuardString(row["waiverApprover"], `${at}.waiverApprover`)),
    impactAssessment: (row["impactAssessment"] === null ? null : parseTextField(row["impactAssessment"], `${at}.impactAssessment`)),
    resolutionPlan: architectProgramSnapshotGuardArray(row["resolutionPlan"], `${at}.resolutionPlan`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.resolutionPlan[${index}]`)),
    relatedRequirementIds: architectProgramSnapshotGuardArray(row["relatedRequirementIds"], `${at}.relatedRequirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedRequirementIds[${index}]`)),
    relatedDecisionIds: architectProgramSnapshotGuardArray(row["relatedDecisionIds"], `${at}.relatedDecisionIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedDecisionIds[${index}]`)),
    monitoringFrequency: (row["monitoringFrequency"] === null ? null : architectProgramSnapshotGuardString(row["monitoringFrequency"], `${at}.monitoringFrequency`)),
    complianceStatus: parseValidationStatus(row["complianceStatus"], `${at}.complianceStatus`),
    exceptions: architectProgramSnapshotGuardArray(row["exceptions"], `${at}.exceptions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.exceptions[${index}]`)),
    traceLinks: architectProgramSnapshotGuardArray(row["traceLinks"], `${at}.traceLinks`).map((item, index) => parseTraceLink(item, `${at}.traceLinks[${index}]`)),
    escalationContactId: (row["escalationContactId"] === null ? null : architectProgramSnapshotGuardString(row["escalationContactId"], `${at}.escalationContactId`)),
  };
}

export interface Decision {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly decisionStatement: TextField;
  readonly context: TextField;
  readonly optionsConsidered: readonly string[];
  readonly selectedOptionId: string | null;
  readonly rationale: TextField;
  readonly decisionMakerIds: readonly string[];
  readonly consultedIds: readonly string[];
  readonly informedIds: readonly string[];
  readonly decisionDate: string | null;
  readonly effectiveDate: string | null;
  readonly reversalConditions: readonly string[];
  readonly impactedRequirementIds: readonly string[];
  readonly impactedElementIds: readonly string[];
  readonly costImpact: Binary64Transport | null;
  readonly scheduleImpact: string | null;
  readonly riskImpact: readonly string[];
  readonly approvalStatus: ValidationStatus;
  readonly meetingRef: string | null;
  readonly artifactRefs: readonly string[];
}

export function parseDecision(value: unknown, at = "$"): Decision {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "decisionStatement", "context", "optionsConsidered", "selectedOptionId", "rationale", "decisionMakerIds", "consultedIds", "informedIds", "decisionDate", "effectiveDate", "reversalConditions", "impactedRequirementIds", "impactedElementIds", "costImpact", "scheduleImpact", "riskImpact", "approvalStatus", "meetingRef", "artifactRefs"]);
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
    decisionStatement: parseTextField(row["decisionStatement"], `${at}.decisionStatement`),
    context: parseTextField(row["context"], `${at}.context`),
    optionsConsidered: architectProgramSnapshotGuardArray(row["optionsConsidered"], `${at}.optionsConsidered`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.optionsConsidered[${index}]`)),
    selectedOptionId: (row["selectedOptionId"] === null ? null : architectProgramSnapshotGuardString(row["selectedOptionId"], `${at}.selectedOptionId`)),
    rationale: parseTextField(row["rationale"], `${at}.rationale`),
    decisionMakerIds: architectProgramSnapshotGuardArray(row["decisionMakerIds"], `${at}.decisionMakerIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.decisionMakerIds[${index}]`)),
    consultedIds: architectProgramSnapshotGuardArray(row["consultedIds"], `${at}.consultedIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.consultedIds[${index}]`)),
    informedIds: architectProgramSnapshotGuardArray(row["informedIds"], `${at}.informedIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.informedIds[${index}]`)),
    decisionDate: (row["decisionDate"] === null ? null : architectProgramSnapshotGuardString(row["decisionDate"], `${at}.decisionDate`)),
    effectiveDate: (row["effectiveDate"] === null ? null : architectProgramSnapshotGuardString(row["effectiveDate"], `${at}.effectiveDate`)),
    reversalConditions: architectProgramSnapshotGuardArray(row["reversalConditions"], `${at}.reversalConditions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.reversalConditions[${index}]`)),
    impactedRequirementIds: architectProgramSnapshotGuardArray(row["impactedRequirementIds"], `${at}.impactedRequirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.impactedRequirementIds[${index}]`)),
    impactedElementIds: architectProgramSnapshotGuardArray(row["impactedElementIds"], `${at}.impactedElementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.impactedElementIds[${index}]`)),
    costImpact: (row["costImpact"] === null ? null : parseBinary64Transport(row["costImpact"], `${at}.costImpact`)),
    scheduleImpact: (row["scheduleImpact"] === null ? null : architectProgramSnapshotGuardString(row["scheduleImpact"], `${at}.scheduleImpact`)),
    riskImpact: architectProgramSnapshotGuardArray(row["riskImpact"], `${at}.riskImpact`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.riskImpact[${index}]`)),
    approvalStatus: parseValidationStatus(row["approvalStatus"], `${at}.approvalStatus`),
    meetingRef: (row["meetingRef"] === null ? null : architectProgramSnapshotGuardString(row["meetingRef"], `${at}.meetingRef`)),
    artifactRefs: architectProgramSnapshotGuardArray(row["artifactRefs"], `${at}.artifactRefs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.artifactRefs[${index}]`)),
  };
}

export interface Governance {
  readonly id: string;
  readonly framework: string;
  readonly roles: readonly string[];
  readonly responsibilities: readonly string[];
  readonly approvalMatrix: readonly string[];
  readonly escalationPaths: readonly string[];
  readonly meetingCadence: readonly string[];
  readonly decisionRights: readonly string[];
  readonly changeControlProcess: readonly string[];
  readonly qualityPolicy: TextField;
  readonly riskAppetite: string | null;
  readonly complianceObligations: readonly string[];
  readonly auditSchedule: string | null;
  readonly documentControl: readonly string[];
  readonly stakeholderEngagementPlan: readonly string[];
  readonly ethicsPolicy: readonly string[];
  readonly dataGovernance: readonly string[];
  readonly ownerId: string | null;
  readonly reviewCycle: string | null;
  readonly reviewHierarchy: readonly string[];
  readonly policyOwnershipId: string | null;
  readonly requirementOwnershipId: string | null;
  readonly riskOwnershipId: string | null;
  readonly reportingFrequency: string | null;
  readonly accountabilityRules: readonly string[];
  readonly exceptionManagement: readonly string[];
  readonly governancePerformance: readonly string[];
}

export function parseGovernance(value: unknown, at = "$"): Governance {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "framework", "roles", "responsibilities", "approvalMatrix", "escalationPaths", "meetingCadence", "decisionRights", "changeControlProcess", "qualityPolicy", "riskAppetite", "complianceObligations", "auditSchedule", "documentControl", "stakeholderEngagementPlan", "ethicsPolicy", "dataGovernance", "ownerId", "reviewCycle", "reviewHierarchy", "policyOwnershipId", "requirementOwnershipId", "riskOwnershipId", "reportingFrequency", "accountabilityRules", "exceptionManagement", "governancePerformance"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    framework: architectProgramSnapshotGuardString(row["framework"], `${at}.framework`),
    roles: architectProgramSnapshotGuardArray(row["roles"], `${at}.roles`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.roles[${index}]`)),
    responsibilities: architectProgramSnapshotGuardArray(row["responsibilities"], `${at}.responsibilities`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.responsibilities[${index}]`)),
    approvalMatrix: architectProgramSnapshotGuardArray(row["approvalMatrix"], `${at}.approvalMatrix`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.approvalMatrix[${index}]`)),
    escalationPaths: architectProgramSnapshotGuardArray(row["escalationPaths"], `${at}.escalationPaths`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.escalationPaths[${index}]`)),
    meetingCadence: architectProgramSnapshotGuardArray(row["meetingCadence"], `${at}.meetingCadence`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.meetingCadence[${index}]`)),
    decisionRights: architectProgramSnapshotGuardArray(row["decisionRights"], `${at}.decisionRights`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.decisionRights[${index}]`)),
    changeControlProcess: architectProgramSnapshotGuardArray(row["changeControlProcess"], `${at}.changeControlProcess`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.changeControlProcess[${index}]`)),
    qualityPolicy: parseTextField(row["qualityPolicy"], `${at}.qualityPolicy`),
    riskAppetite: (row["riskAppetite"] === null ? null : architectProgramSnapshotGuardString(row["riskAppetite"], `${at}.riskAppetite`)),
    complianceObligations: architectProgramSnapshotGuardArray(row["complianceObligations"], `${at}.complianceObligations`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.complianceObligations[${index}]`)),
    auditSchedule: (row["auditSchedule"] === null ? null : architectProgramSnapshotGuardString(row["auditSchedule"], `${at}.auditSchedule`)),
    documentControl: architectProgramSnapshotGuardArray(row["documentControl"], `${at}.documentControl`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.documentControl[${index}]`)),
    stakeholderEngagementPlan: architectProgramSnapshotGuardArray(row["stakeholderEngagementPlan"], `${at}.stakeholderEngagementPlan`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.stakeholderEngagementPlan[${index}]`)),
    ethicsPolicy: architectProgramSnapshotGuardArray(row["ethicsPolicy"], `${at}.ethicsPolicy`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.ethicsPolicy[${index}]`)),
    dataGovernance: architectProgramSnapshotGuardArray(row["dataGovernance"], `${at}.dataGovernance`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.dataGovernance[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    reviewCycle: (row["reviewCycle"] === null ? null : architectProgramSnapshotGuardString(row["reviewCycle"], `${at}.reviewCycle`)),
    reviewHierarchy: architectProgramSnapshotGuardArray(row["reviewHierarchy"], `${at}.reviewHierarchy`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.reviewHierarchy[${index}]`)),
    policyOwnershipId: (row["policyOwnershipId"] === null ? null : architectProgramSnapshotGuardString(row["policyOwnershipId"], `${at}.policyOwnershipId`)),
    requirementOwnershipId: (row["requirementOwnershipId"] === null ? null : architectProgramSnapshotGuardString(row["requirementOwnershipId"], `${at}.requirementOwnershipId`)),
    riskOwnershipId: (row["riskOwnershipId"] === null ? null : architectProgramSnapshotGuardString(row["riskOwnershipId"], `${at}.riskOwnershipId`)),
    reportingFrequency: (row["reportingFrequency"] === null ? null : architectProgramSnapshotGuardString(row["reportingFrequency"], `${at}.reportingFrequency`)),
    accountabilityRules: architectProgramSnapshotGuardArray(row["accountabilityRules"], `${at}.accountabilityRules`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.accountabilityRules[${index}]`)),
    exceptionManagement: architectProgramSnapshotGuardArray(row["exceptionManagement"], `${at}.exceptionManagement`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.exceptionManagement[${index}]`)),
    governancePerformance: architectProgramSnapshotGuardArray(row["governancePerformance"], `${at}.governancePerformance`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.governancePerformance[${index}]`)),
  };
}

export interface Issue {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly issueType: string;
  readonly summary: TextField;
  readonly issueDescription: TextField;
  readonly severity: IssueSeverity;
  readonly issuePriority: Priority;
  readonly reporterId: string | null;
  readonly assigneeId: string | null;
  readonly affectedEntityIds: readonly string[];
  readonly rootCause: TextField | null;
  readonly resolution: TextField | null;
  readonly workaround: TextField | null;
  readonly dueDate: string | null;
  readonly resolvedDate: string | null;
  readonly relatedConflictIds: readonly string[];
  readonly relatedRiskIds: readonly string[];
  readonly decisionId: string | null;
  readonly comments: readonly TaggedNote[];
  readonly attachments: readonly string[];
  readonly escalationLevel: string | null;
}

export function parseIssue(value: unknown, at = "$"): Issue {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "issueType", "summary", "issueDescription", "severity", "issuePriority", "reporterId", "assigneeId", "affectedEntityIds", "rootCause", "resolution", "workaround", "dueDate", "resolvedDate", "relatedConflictIds", "relatedRiskIds", "decisionId", "comments", "attachments", "escalationLevel"]);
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
    issueType: architectProgramSnapshotGuardString(row["issueType"], `${at}.issueType`),
    summary: parseTextField(row["summary"], `${at}.summary`),
    issueDescription: parseTextField(row["issueDescription"], `${at}.issueDescription`),
    severity: parseIssueSeverity(row["severity"], `${at}.severity`),
    issuePriority: parsePriority(row["issuePriority"], `${at}.issuePriority`),
    reporterId: (row["reporterId"] === null ? null : architectProgramSnapshotGuardString(row["reporterId"], `${at}.reporterId`)),
    assigneeId: (row["assigneeId"] === null ? null : architectProgramSnapshotGuardString(row["assigneeId"], `${at}.assigneeId`)),
    affectedEntityIds: architectProgramSnapshotGuardArray(row["affectedEntityIds"], `${at}.affectedEntityIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.affectedEntityIds[${index}]`)),
    rootCause: (row["rootCause"] === null ? null : parseTextField(row["rootCause"], `${at}.rootCause`)),
    resolution: (row["resolution"] === null ? null : parseTextField(row["resolution"], `${at}.resolution`)),
    workaround: (row["workaround"] === null ? null : parseTextField(row["workaround"], `${at}.workaround`)),
    dueDate: (row["dueDate"] === null ? null : architectProgramSnapshotGuardString(row["dueDate"], `${at}.dueDate`)),
    resolvedDate: (row["resolvedDate"] === null ? null : architectProgramSnapshotGuardString(row["resolvedDate"], `${at}.resolvedDate`)),
    relatedConflictIds: architectProgramSnapshotGuardArray(row["relatedConflictIds"], `${at}.relatedConflictIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedConflictIds[${index}]`)),
    relatedRiskIds: architectProgramSnapshotGuardArray(row["relatedRiskIds"], `${at}.relatedRiskIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedRiskIds[${index}]`)),
    decisionId: (row["decisionId"] === null ? null : architectProgramSnapshotGuardString(row["decisionId"], `${at}.decisionId`)),
    comments: architectProgramSnapshotGuardArray(row["comments"], `${at}.comments`).map((item, index) => parseTaggedNote(item, `${at}.comments[${index}]`)),
    attachments: architectProgramSnapshotGuardArray(row["attachments"], `${at}.attachments`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.attachments[${index}]`)),
    escalationLevel: (row["escalationLevel"] === null ? null : architectProgramSnapshotGuardString(row["escalationLevel"], `${at}.escalationLevel`)),
  };
}

export interface KnowledgeRecord {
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
  readonly category: string;
  readonly summary: TextField;
  readonly content: TextField;
  readonly sources: readonly string[];
  readonly references: readonly string[];
  readonly lessonsLearned: readonly string[];
  readonly bestPractices: readonly string[];
  readonly applicableSectors: readonly string[];
  readonly relatedEntityKinds: readonly string[];
  readonly authorIds: readonly string[];
  readonly expertiseLevel: string | null;
  readonly validationStatus: ValidationStatus;
  readonly lastReviewed: string | null;
  readonly keywords: readonly string[];
  readonly attachments: readonly string[];
  readonly citations: readonly string[];
  readonly usageCount: Unsigned64Transport;
}

export function parseKnowledgeRecord(value: unknown, at = "$"): KnowledgeRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "topic", "category", "summary", "content", "sources", "references", "lessonsLearned", "bestPractices", "applicableSectors", "relatedEntityKinds", "authorIds", "expertiseLevel", "validationStatus", "lastReviewed", "keywords", "attachments", "citations", "usageCount"]);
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
    category: architectProgramSnapshotGuardString(row["category"], `${at}.category`),
    summary: parseTextField(row["summary"], `${at}.summary`),
    content: parseTextField(row["content"], `${at}.content`),
    sources: architectProgramSnapshotGuardArray(row["sources"], `${at}.sources`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.sources[${index}]`)),
    references: architectProgramSnapshotGuardArray(row["references"], `${at}.references`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.references[${index}]`)),
    lessonsLearned: architectProgramSnapshotGuardArray(row["lessonsLearned"], `${at}.lessonsLearned`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.lessonsLearned[${index}]`)),
    bestPractices: architectProgramSnapshotGuardArray(row["bestPractices"], `${at}.bestPractices`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.bestPractices[${index}]`)),
    applicableSectors: architectProgramSnapshotGuardArray(row["applicableSectors"], `${at}.applicableSectors`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.applicableSectors[${index}]`)),
    relatedEntityKinds: architectProgramSnapshotGuardArray(row["relatedEntityKinds"], `${at}.relatedEntityKinds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedEntityKinds[${index}]`)),
    authorIds: architectProgramSnapshotGuardArray(row["authorIds"], `${at}.authorIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.authorIds[${index}]`)),
    expertiseLevel: (row["expertiseLevel"] === null ? null : architectProgramSnapshotGuardString(row["expertiseLevel"], `${at}.expertiseLevel`)),
    validationStatus: parseValidationStatus(row["validationStatus"], `${at}.validationStatus`),
    lastReviewed: (row["lastReviewed"] === null ? null : architectProgramSnapshotGuardString(row["lastReviewed"], `${at}.lastReviewed`)),
    keywords: architectProgramSnapshotGuardArray(row["keywords"], `${at}.keywords`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.keywords[${index}]`)),
    attachments: architectProgramSnapshotGuardArray(row["attachments"], `${at}.attachments`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.attachments[${index}]`)),
    citations: architectProgramSnapshotGuardArray(row["citations"], `${at}.citations`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.citations[${index}]`)),
    usageCount: parseUnsigned64Transport(row["usageCount"], `${at}.usageCount`),
  };
}

export interface MeetingRecord {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly meetingType: string;
  readonly scheduledDate: string | null;
  readonly duration: string | null;
  readonly location: string | null;
  readonly chairId: string | null;
  readonly attendeeIds: readonly string[];
  readonly agendaItems: readonly string[];
  readonly minutes: TextField | null;
  readonly actionItems: readonly string[];
  readonly decisionsMade: readonly string[];
  readonly artifactRefs: readonly string[];
  readonly followUpDate: string | null;
  readonly recordingRef: string | null;
  readonly quorumMet: boolean;
  readonly meetingStatus: LifecycleStatus;
  readonly workshopId: string | null;
  readonly stakeholderIds: readonly string[];
  readonly requirementIds: readonly string[];
  readonly issueIds: readonly string[];
  readonly approvalIds: readonly string[];
}

export function parseMeetingRecord(value: unknown, at = "$"): MeetingRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "meetingType", "scheduledDate", "duration", "location", "chairId", "attendeeIds", "agendaItems", "minutes", "actionItems", "decisionsMade", "artifactRefs", "followUpDate", "recordingRef", "quorumMet", "meetingStatus", "workshopId", "stakeholderIds", "requirementIds", "issueIds", "approvalIds"]);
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
    meetingType: architectProgramSnapshotGuardString(row["meetingType"], `${at}.meetingType`),
    scheduledDate: (row["scheduledDate"] === null ? null : architectProgramSnapshotGuardString(row["scheduledDate"], `${at}.scheduledDate`)),
    duration: (row["duration"] === null ? null : architectProgramSnapshotGuardString(row["duration"], `${at}.duration`)),
    location: (row["location"] === null ? null : architectProgramSnapshotGuardString(row["location"], `${at}.location`)),
    chairId: (row["chairId"] === null ? null : architectProgramSnapshotGuardString(row["chairId"], `${at}.chairId`)),
    attendeeIds: architectProgramSnapshotGuardArray(row["attendeeIds"], `${at}.attendeeIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.attendeeIds[${index}]`)),
    agendaItems: architectProgramSnapshotGuardArray(row["agendaItems"], `${at}.agendaItems`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.agendaItems[${index}]`)),
    minutes: (row["minutes"] === null ? null : parseTextField(row["minutes"], `${at}.minutes`)),
    actionItems: architectProgramSnapshotGuardArray(row["actionItems"], `${at}.actionItems`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.actionItems[${index}]`)),
    decisionsMade: architectProgramSnapshotGuardArray(row["decisionsMade"], `${at}.decisionsMade`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.decisionsMade[${index}]`)),
    artifactRefs: architectProgramSnapshotGuardArray(row["artifactRefs"], `${at}.artifactRefs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.artifactRefs[${index}]`)),
    followUpDate: (row["followUpDate"] === null ? null : architectProgramSnapshotGuardString(row["followUpDate"], `${at}.followUpDate`)),
    recordingRef: (row["recordingRef"] === null ? null : architectProgramSnapshotGuardString(row["recordingRef"], `${at}.recordingRef`)),
    quorumMet: architectProgramSnapshotGuardBoolean(row["quorumMet"], `${at}.quorumMet`),
    meetingStatus: parseLifecycleStatus(row["meetingStatus"], `${at}.meetingStatus`),
    workshopId: (row["workshopId"] === null ? null : architectProgramSnapshotGuardString(row["workshopId"], `${at}.workshopId`)),
    stakeholderIds: architectProgramSnapshotGuardArray(row["stakeholderIds"], `${at}.stakeholderIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.stakeholderIds[${index}]`)),
    requirementIds: architectProgramSnapshotGuardArray(row["requirementIds"], `${at}.requirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.requirementIds[${index}]`)),
    issueIds: architectProgramSnapshotGuardArray(row["issueIds"], `${at}.issueIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.issueIds[${index}]`)),
    approvalIds: architectProgramSnapshotGuardArray(row["approvalIds"], `${at}.approvalIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.approvalIds[${index}]`)),
  };
}

export interface OptionEvaluation {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly optionName: string;
  readonly optionDescription: TextField;
  readonly scenarioId: string | null;
  readonly criteriaIds: readonly string[];
  readonly scores: readonly Binary64Transport[];
  readonly weightedScore: Binary64Transport | null;
  readonly costEstimate: Binary64Transport | null;
  readonly scheduleEstimate: string | null;
  readonly riskSummary: readonly string[];
  readonly benefits: readonly string[];
  readonly drawbacks: readonly string[];
  readonly assumptions: readonly string[];
  readonly dependencies: readonly string[];
  readonly stakeholderFeedback: readonly TaggedNote[];
  readonly recommendation: string | null;
  readonly decisionId: string | null;
  readonly evaluationStatus: ValidationStatus;
  readonly evaluatorIds: readonly string[];
  readonly evaluationDate: string | null;
}

export function parseOptionEvaluation(value: unknown, at = "$"): OptionEvaluation {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "optionName", "optionDescription", "scenarioId", "criteriaIds", "scores", "weightedScore", "costEstimate", "scheduleEstimate", "riskSummary", "benefits", "drawbacks", "assumptions", "dependencies", "stakeholderFeedback", "recommendation", "decisionId", "evaluationStatus", "evaluatorIds", "evaluationDate"]);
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
    optionName: architectProgramSnapshotGuardString(row["optionName"], `${at}.optionName`),
    optionDescription: parseTextField(row["optionDescription"], `${at}.optionDescription`),
    scenarioId: (row["scenarioId"] === null ? null : architectProgramSnapshotGuardString(row["scenarioId"], `${at}.scenarioId`)),
    criteriaIds: architectProgramSnapshotGuardArray(row["criteriaIds"], `${at}.criteriaIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.criteriaIds[${index}]`)),
    scores: architectProgramSnapshotGuardArray(row["scores"], `${at}.scores`).map((item, index) => parseBinary64Transport(item, `${at}.scores[${index}]`)),
    weightedScore: (row["weightedScore"] === null ? null : parseBinary64Transport(row["weightedScore"], `${at}.weightedScore`)),
    costEstimate: (row["costEstimate"] === null ? null : parseBinary64Transport(row["costEstimate"], `${at}.costEstimate`)),
    scheduleEstimate: (row["scheduleEstimate"] === null ? null : architectProgramSnapshotGuardString(row["scheduleEstimate"], `${at}.scheduleEstimate`)),
    riskSummary: architectProgramSnapshotGuardArray(row["riskSummary"], `${at}.riskSummary`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.riskSummary[${index}]`)),
    benefits: architectProgramSnapshotGuardArray(row["benefits"], `${at}.benefits`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.benefits[${index}]`)),
    drawbacks: architectProgramSnapshotGuardArray(row["drawbacks"], `${at}.drawbacks`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.drawbacks[${index}]`)),
    assumptions: architectProgramSnapshotGuardArray(row["assumptions"], `${at}.assumptions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.assumptions[${index}]`)),
    dependencies: architectProgramSnapshotGuardArray(row["dependencies"], `${at}.dependencies`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.dependencies[${index}]`)),
    stakeholderFeedback: architectProgramSnapshotGuardArray(row["stakeholderFeedback"], `${at}.stakeholderFeedback`).map((item, index) => parseTaggedNote(item, `${at}.stakeholderFeedback[${index}]`)),
    recommendation: (row["recommendation"] === null ? null : architectProgramSnapshotGuardString(row["recommendation"], `${at}.recommendation`)),
    decisionId: (row["decisionId"] === null ? null : architectProgramSnapshotGuardString(row["decisionId"], `${at}.decisionId`)),
    evaluationStatus: parseValidationStatus(row["evaluationStatus"], `${at}.evaluationStatus`),
    evaluatorIds: architectProgramSnapshotGuardArray(row["evaluatorIds"], `${at}.evaluatorIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.evaluatorIds[${index}]`)),
    evaluationDate: (row["evaluationDate"] === null ? null : architectProgramSnapshotGuardString(row["evaluationDate"], `${at}.evaluationDate`)),
  };
}

export interface PerformanceCriterion {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly criterion: string;
  readonly metric: string;
  readonly target: Binary64Transport | null;
  readonly unit: string | null;
  readonly minimum: Binary64Transport | null;
  readonly maximum: Binary64Transport | null;
  readonly measurementMethod: string | null;
  readonly frequency: string | null;
  readonly requirementIds: readonly string[];
  readonly elementIds: readonly string[];
  readonly baseline: Binary64Transport | null;
  readonly benchmarkRef: string | null;
  readonly weight: Binary64Transport | null;
  readonly dataSource: string | null;
  readonly reportingCadence: string | null;
  readonly ownerId: string | null;
  readonly verificationPlan: string | null;
  readonly penaltyThreshold: Binary64Transport | null;
  readonly incentiveThreshold: Binary64Transport | null;
}

export function parsePerformanceCriterion(value: unknown, at = "$"): PerformanceCriterion {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "criterion", "metric", "target", "unit", "minimum", "maximum", "measurementMethod", "frequency", "requirementIds", "elementIds", "baseline", "benchmarkRef", "weight", "dataSource", "reportingCadence", "ownerId", "verificationPlan", "penaltyThreshold", "incentiveThreshold"]);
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
    criterion: architectProgramSnapshotGuardString(row["criterion"], `${at}.criterion`),
    metric: architectProgramSnapshotGuardString(row["metric"], `${at}.metric`),
    target: (row["target"] === null ? null : parseBinary64Transport(row["target"], `${at}.target`)),
    unit: (row["unit"] === null ? null : architectProgramSnapshotGuardString(row["unit"], `${at}.unit`)),
    minimum: (row["minimum"] === null ? null : parseBinary64Transport(row["minimum"], `${at}.minimum`)),
    maximum: (row["maximum"] === null ? null : parseBinary64Transport(row["maximum"], `${at}.maximum`)),
    measurementMethod: (row["measurementMethod"] === null ? null : architectProgramSnapshotGuardString(row["measurementMethod"], `${at}.measurementMethod`)),
    frequency: (row["frequency"] === null ? null : architectProgramSnapshotGuardString(row["frequency"], `${at}.frequency`)),
    requirementIds: architectProgramSnapshotGuardArray(row["requirementIds"], `${at}.requirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.requirementIds[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    baseline: (row["baseline"] === null ? null : parseBinary64Transport(row["baseline"], `${at}.baseline`)),
    benchmarkRef: (row["benchmarkRef"] === null ? null : architectProgramSnapshotGuardString(row["benchmarkRef"], `${at}.benchmarkRef`)),
    weight: (row["weight"] === null ? null : parseBinary64Transport(row["weight"], `${at}.weight`)),
    dataSource: (row["dataSource"] === null ? null : architectProgramSnapshotGuardString(row["dataSource"], `${at}.dataSource`)),
    reportingCadence: (row["reportingCadence"] === null ? null : architectProgramSnapshotGuardString(row["reportingCadence"], `${at}.reportingCadence`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    verificationPlan: (row["verificationPlan"] === null ? null : architectProgramSnapshotGuardString(row["verificationPlan"], `${at}.verificationPlan`)),
    penaltyThreshold: (row["penaltyThreshold"] === null ? null : parseBinary64Transport(row["penaltyThreshold"], `${at}.penaltyThreshold`)),
    incentiveThreshold: (row["incentiveThreshold"] === null ? null : parseBinary64Transport(row["incentiveThreshold"], `${at}.incentiveThreshold`)),
  };
}

export interface PriorityRecord {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly subjectId: string;
  readonly subjectKind: string;
  readonly rankedPriority: Priority;
  readonly rank: number | null;
  readonly weight: Binary64Transport | null;
  readonly rationale: TextField | null;
  readonly decisionId: string | null;
  readonly stakeholderIds: readonly string[];
  readonly effectiveFrom: string | null;
  readonly effectiveUntil: string | null;
  readonly reviewCycle: string | null;
  readonly dependencies: readonly string[];
  readonly conflicts: readonly string[];
  readonly scoringMethod: string | null;
  readonly score: Binary64Transport | null;
  readonly criteria: readonly string[];
  readonly approvedBy: string | null;
  readonly approvalDate: string | null;
  readonly rankingNotes: readonly TaggedNote[];
}

export function parsePriorityRecord(value: unknown, at = "$"): PriorityRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "subjectId", "subjectKind", "rankedPriority", "rank", "weight", "rationale", "decisionId", "stakeholderIds", "effectiveFrom", "effectiveUntil", "reviewCycle", "dependencies", "conflicts", "scoringMethod", "score", "criteria", "approvedBy", "approvalDate", "rankingNotes"]);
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
    subjectId: architectProgramSnapshotGuardString(row["subjectId"], `${at}.subjectId`),
    subjectKind: architectProgramSnapshotGuardString(row["subjectKind"], `${at}.subjectKind`),
    rankedPriority: parsePriority(row["rankedPriority"], `${at}.rankedPriority`),
    rank: (row["rank"] === null ? null : architectProgramSnapshotGuardInteger(row["rank"], `${at}.rank`, {"minimum": 0, "maximum": 4294967295})),
    weight: (row["weight"] === null ? null : parseBinary64Transport(row["weight"], `${at}.weight`)),
    rationale: (row["rationale"] === null ? null : parseTextField(row["rationale"], `${at}.rationale`)),
    decisionId: (row["decisionId"] === null ? null : architectProgramSnapshotGuardString(row["decisionId"], `${at}.decisionId`)),
    stakeholderIds: architectProgramSnapshotGuardArray(row["stakeholderIds"], `${at}.stakeholderIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.stakeholderIds[${index}]`)),
    effectiveFrom: (row["effectiveFrom"] === null ? null : architectProgramSnapshotGuardString(row["effectiveFrom"], `${at}.effectiveFrom`)),
    effectiveUntil: (row["effectiveUntil"] === null ? null : architectProgramSnapshotGuardString(row["effectiveUntil"], `${at}.effectiveUntil`)),
    reviewCycle: (row["reviewCycle"] === null ? null : architectProgramSnapshotGuardString(row["reviewCycle"], `${at}.reviewCycle`)),
    dependencies: architectProgramSnapshotGuardArray(row["dependencies"], `${at}.dependencies`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.dependencies[${index}]`)),
    conflicts: architectProgramSnapshotGuardArray(row["conflicts"], `${at}.conflicts`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.conflicts[${index}]`)),
    scoringMethod: (row["scoringMethod"] === null ? null : architectProgramSnapshotGuardString(row["scoringMethod"], `${at}.scoringMethod`)),
    score: (row["score"] === null ? null : parseBinary64Transport(row["score"], `${at}.score`)),
    criteria: architectProgramSnapshotGuardArray(row["criteria"], `${at}.criteria`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.criteria[${index}]`)),
    approvedBy: (row["approvedBy"] === null ? null : architectProgramSnapshotGuardString(row["approvedBy"], `${at}.approvedBy`)),
    approvalDate: (row["approvalDate"] === null ? null : architectProgramSnapshotGuardString(row["approvalDate"], `${at}.approvalDate`)),
    rankingNotes: architectProgramSnapshotGuardArray(row["rankingNotes"], `${at}.rankingNotes`).map((item, index) => parseTaggedNote(item, `${at}.rankingNotes[${index}]`)),
  };
}

export interface ProgramMeta {
  readonly schema: string;
  readonly documentId: string;
  readonly title: string;
  readonly subtitle: string | null;
  readonly purpose: TextField;
  readonly terminology: readonly string[];
  readonly classification: readonly string[];
  readonly industrySector: string;
  readonly projectType: string;
  readonly locale: string;
  readonly revision: string;
  readonly authorIds: readonly string[];
  readonly sourceSystem: string | null;
  readonly exportProfile: string | null;
  readonly timestamps: TimestampMeta;
}

export function parseProgramMeta(value: unknown, at = "$"): ProgramMeta {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["schema", "documentId", "title", "subtitle", "purpose", "terminology", "classification", "industrySector", "projectType", "locale", "revision", "authorIds", "sourceSystem", "exportProfile", "timestamps"]);
  return {
    schema: architectProgramSnapshotGuardString(row["schema"], `${at}.schema`),
    documentId: architectProgramSnapshotGuardString(row["documentId"], `${at}.documentId`),
    title: architectProgramSnapshotGuardString(row["title"], `${at}.title`),
    subtitle: (row["subtitle"] === null ? null : architectProgramSnapshotGuardString(row["subtitle"], `${at}.subtitle`)),
    purpose: parseTextField(row["purpose"], `${at}.purpose`),
    terminology: architectProgramSnapshotGuardArray(row["terminology"], `${at}.terminology`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.terminology[${index}]`)),
    classification: architectProgramSnapshotGuardArray(row["classification"], `${at}.classification`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.classification[${index}]`)),
    industrySector: architectProgramSnapshotGuardString(row["industrySector"], `${at}.industrySector`),
    projectType: architectProgramSnapshotGuardString(row["projectType"], `${at}.projectType`),
    locale: architectProgramSnapshotGuardString(row["locale"], `${at}.locale`),
    revision: architectProgramSnapshotGuardString(row["revision"], `${at}.revision`),
    authorIds: architectProgramSnapshotGuardArray(row["authorIds"], `${at}.authorIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.authorIds[${index}]`)),
    sourceSystem: (row["sourceSystem"] === null ? null : architectProgramSnapshotGuardString(row["sourceSystem"], `${at}.sourceSystem`)),
    exportProfile: (row["exportProfile"] === null ? null : architectProgramSnapshotGuardString(row["exportProfile"], `${at}.exportProfile`)),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
  };
}

export interface ProjectDefinition {
  readonly id: string;
  readonly code: string;
  readonly clientName: string;
  readonly ownerOrganization: string;
  readonly briefSummary: TextField;
  readonly problemStatement: TextField;
  readonly vision: TextField;
  readonly mission: TextField;
  readonly objectives: readonly string[];
  readonly successCriteria: readonly string[];
  readonly projectPriorities: readonly Priority[];
  readonly completionCriteria: readonly string[];
  readonly decisionCriteria: readonly string[];
  readonly scopeInclusions: readonly string[];
  readonly scopeExclusions: readonly string[];
  readonly assumptions: readonly string[];
  readonly constraintsSummary: readonly string[];
  readonly dependencies: readonly string[];
  readonly deliverables: readonly string[];
  readonly phases: readonly string[];
  readonly geographicContext: TextField;
  readonly developmentContext: TextField;
  readonly operationalContext: TextField;
  readonly regulatoryContext: readonly string[];
  readonly fundingModel: string;
  readonly ownership: Ownership;
  readonly timestamps: TimestampMeta;
}

export function parseProjectDefinition(value: unknown, at = "$"): ProjectDefinition {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "code", "clientName", "ownerOrganization", "briefSummary", "problemStatement", "vision", "mission", "objectives", "successCriteria", "projectPriorities", "completionCriteria", "decisionCriteria", "scopeInclusions", "scopeExclusions", "assumptions", "constraintsSummary", "dependencies", "deliverables", "phases", "geographicContext", "developmentContext", "operationalContext", "regulatoryContext", "fundingModel", "ownership", "timestamps"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    code: architectProgramSnapshotGuardString(row["code"], `${at}.code`),
    clientName: architectProgramSnapshotGuardString(row["clientName"], `${at}.clientName`),
    ownerOrganization: architectProgramSnapshotGuardString(row["ownerOrganization"], `${at}.ownerOrganization`),
    briefSummary: parseTextField(row["briefSummary"], `${at}.briefSummary`),
    problemStatement: parseTextField(row["problemStatement"], `${at}.problemStatement`),
    vision: parseTextField(row["vision"], `${at}.vision`),
    mission: parseTextField(row["mission"], `${at}.mission`),
    objectives: architectProgramSnapshotGuardArray(row["objectives"], `${at}.objectives`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.objectives[${index}]`)),
    successCriteria: architectProgramSnapshotGuardArray(row["successCriteria"], `${at}.successCriteria`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.successCriteria[${index}]`)),
    projectPriorities: architectProgramSnapshotGuardArray(row["projectPriorities"], `${at}.projectPriorities`).map((item, index) => parsePriority(item, `${at}.projectPriorities[${index}]`)),
    completionCriteria: architectProgramSnapshotGuardArray(row["completionCriteria"], `${at}.completionCriteria`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.completionCriteria[${index}]`)),
    decisionCriteria: architectProgramSnapshotGuardArray(row["decisionCriteria"], `${at}.decisionCriteria`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.decisionCriteria[${index}]`)),
    scopeInclusions: architectProgramSnapshotGuardArray(row["scopeInclusions"], `${at}.scopeInclusions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.scopeInclusions[${index}]`)),
    scopeExclusions: architectProgramSnapshotGuardArray(row["scopeExclusions"], `${at}.scopeExclusions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.scopeExclusions[${index}]`)),
    assumptions: architectProgramSnapshotGuardArray(row["assumptions"], `${at}.assumptions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.assumptions[${index}]`)),
    constraintsSummary: architectProgramSnapshotGuardArray(row["constraintsSummary"], `${at}.constraintsSummary`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.constraintsSummary[${index}]`)),
    dependencies: architectProgramSnapshotGuardArray(row["dependencies"], `${at}.dependencies`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.dependencies[${index}]`)),
    deliverables: architectProgramSnapshotGuardArray(row["deliverables"], `${at}.deliverables`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.deliverables[${index}]`)),
    phases: architectProgramSnapshotGuardArray(row["phases"], `${at}.phases`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.phases[${index}]`)),
    geographicContext: parseTextField(row["geographicContext"], `${at}.geographicContext`),
    developmentContext: parseTextField(row["developmentContext"], `${at}.developmentContext`),
    operationalContext: parseTextField(row["operationalContext"], `${at}.operationalContext`),
    regulatoryContext: architectProgramSnapshotGuardArray(row["regulatoryContext"], `${at}.regulatoryContext`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.regulatoryContext[${index}]`)),
    fundingModel: architectProgramSnapshotGuardString(row["fundingModel"], `${at}.fundingModel`),
    ownership: parseOwnership(row["ownership"], `${at}.ownership`),
    timestamps: parseTimestampMeta(row["timestamps"], `${at}.timestamps`),
  };
}

export interface QualityRecord {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly qualityTopic: string;
  readonly standard: string | null;
  readonly targetLevel: string | null;
  readonly inspectionPoints: readonly string[];
  readonly acceptanceCriteria: readonly string[];
  readonly testingRequirements: readonly string[];
  readonly sampleRate: string | null;
  readonly defectCategories: readonly string[];
  readonly correctiveActionProcess: readonly string[];
  readonly elementIds: readonly string[];
  readonly requirementIds: readonly string[];
  readonly supplierRequirements: readonly string[];
  readonly documentationRequirements: readonly string[];
  readonly trainingRequirements: readonly string[];
  readonly auditSchedule: string | null;
  readonly kpis: readonly string[];
  readonly ownerId: string | null;
  readonly certificationTargets: readonly string[];
  readonly continuousImprovement: readonly string[];
}

export function parseQualityRecord(value: unknown, at = "$"): QualityRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "qualityTopic", "standard", "targetLevel", "inspectionPoints", "acceptanceCriteria", "testingRequirements", "sampleRate", "defectCategories", "correctiveActionProcess", "elementIds", "requirementIds", "supplierRequirements", "documentationRequirements", "trainingRequirements", "auditSchedule", "kpis", "ownerId", "certificationTargets", "continuousImprovement"]);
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
    qualityTopic: architectProgramSnapshotGuardString(row["qualityTopic"], `${at}.qualityTopic`),
    standard: (row["standard"] === null ? null : architectProgramSnapshotGuardString(row["standard"], `${at}.standard`)),
    targetLevel: (row["targetLevel"] === null ? null : architectProgramSnapshotGuardString(row["targetLevel"], `${at}.targetLevel`)),
    inspectionPoints: architectProgramSnapshotGuardArray(row["inspectionPoints"], `${at}.inspectionPoints`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.inspectionPoints[${index}]`)),
    acceptanceCriteria: architectProgramSnapshotGuardArray(row["acceptanceCriteria"], `${at}.acceptanceCriteria`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.acceptanceCriteria[${index}]`)),
    testingRequirements: architectProgramSnapshotGuardArray(row["testingRequirements"], `${at}.testingRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.testingRequirements[${index}]`)),
    sampleRate: (row["sampleRate"] === null ? null : architectProgramSnapshotGuardString(row["sampleRate"], `${at}.sampleRate`)),
    defectCategories: architectProgramSnapshotGuardArray(row["defectCategories"], `${at}.defectCategories`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.defectCategories[${index}]`)),
    correctiveActionProcess: architectProgramSnapshotGuardArray(row["correctiveActionProcess"], `${at}.correctiveActionProcess`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.correctiveActionProcess[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    requirementIds: architectProgramSnapshotGuardArray(row["requirementIds"], `${at}.requirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.requirementIds[${index}]`)),
    supplierRequirements: architectProgramSnapshotGuardArray(row["supplierRequirements"], `${at}.supplierRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.supplierRequirements[${index}]`)),
    documentationRequirements: architectProgramSnapshotGuardArray(row["documentationRequirements"], `${at}.documentationRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.documentationRequirements[${index}]`)),
    trainingRequirements: architectProgramSnapshotGuardArray(row["trainingRequirements"], `${at}.trainingRequirements`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.trainingRequirements[${index}]`)),
    auditSchedule: (row["auditSchedule"] === null ? null : architectProgramSnapshotGuardString(row["auditSchedule"], `${at}.auditSchedule`)),
    kpis: architectProgramSnapshotGuardArray(row["kpis"], `${at}.kpis`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.kpis[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    certificationTargets: architectProgramSnapshotGuardArray(row["certificationTargets"], `${at}.certificationTargets`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.certificationTargets[${index}]`)),
    continuousImprovement: architectProgramSnapshotGuardArray(row["continuousImprovement"], `${at}.continuousImprovement`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.continuousImprovement[${index}]`)),
  };
}

export interface ReportRecord {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly kind: ReportKind;
  readonly title: string;
  readonly audience: readonly string[];
  readonly sections: readonly string[];
  readonly generatedAt: string | null;
  readonly generatedBy: string | null;
  readonly analysisIds: readonly string[];
  readonly format: string | null;
  readonly fileRef: string | null;
  readonly distributionList: readonly string[];
  readonly approvalStatus: ValidationStatus;
  readonly approverId: string | null;
  readonly version: string;
  readonly templateId: string | null;
  readonly parameters: readonly string[];
  readonly confidentiality: string | null;
  readonly expiryDate: string | null;
  readonly relatedDecisionIds: readonly string[];
}

export function parseReportRecord(value: unknown, at = "$"): ReportRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "kind", "title", "audience", "sections", "generatedAt", "generatedBy", "analysisIds", "format", "fileRef", "distributionList", "approvalStatus", "approverId", "version", "templateId", "parameters", "confidentiality", "expiryDate", "relatedDecisionIds"]);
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
    kind: parseReportKind(row["kind"], `${at}.kind`),
    title: architectProgramSnapshotGuardString(row["title"], `${at}.title`),
    audience: architectProgramSnapshotGuardArray(row["audience"], `${at}.audience`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.audience[${index}]`)),
    sections: architectProgramSnapshotGuardArray(row["sections"], `${at}.sections`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.sections[${index}]`)),
    generatedAt: (row["generatedAt"] === null ? null : architectProgramSnapshotGuardString(row["generatedAt"], `${at}.generatedAt`)),
    generatedBy: (row["generatedBy"] === null ? null : architectProgramSnapshotGuardString(row["generatedBy"], `${at}.generatedBy`)),
    analysisIds: architectProgramSnapshotGuardArray(row["analysisIds"], `${at}.analysisIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.analysisIds[${index}]`)),
    format: (row["format"] === null ? null : architectProgramSnapshotGuardString(row["format"], `${at}.format`)),
    fileRef: (row["fileRef"] === null ? null : architectProgramSnapshotGuardString(row["fileRef"], `${at}.fileRef`)),
    distributionList: architectProgramSnapshotGuardArray(row["distributionList"], `${at}.distributionList`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.distributionList[${index}]`)),
    approvalStatus: parseValidationStatus(row["approvalStatus"], `${at}.approvalStatus`),
    approverId: (row["approverId"] === null ? null : architectProgramSnapshotGuardString(row["approverId"], `${at}.approverId`)),
    version: architectProgramSnapshotGuardString(row["version"], `${at}.version`),
    templateId: (row["templateId"] === null ? null : architectProgramSnapshotGuardString(row["templateId"], `${at}.templateId`)),
    parameters: architectProgramSnapshotGuardArray(row["parameters"], `${at}.parameters`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.parameters[${index}]`)),
    confidentiality: (row["confidentiality"] === null ? null : architectProgramSnapshotGuardString(row["confidentiality"], `${at}.confidentiality`)),
    expiryDate: (row["expiryDate"] === null ? null : architectProgramSnapshotGuardString(row["expiryDate"], `${at}.expiryDate`)),
    relatedDecisionIds: architectProgramSnapshotGuardArray(row["relatedDecisionIds"], `${at}.relatedDecisionIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedDecisionIds[${index}]`)),
  };
}

export interface Requirement {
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
  readonly kind: RequirementKind;
  readonly statement: TextField;
  readonly rationale: TextField | null;
  readonly source: string | null;
  readonly stakeholderIds: readonly string[];
  readonly elementIds: readonly string[];
  readonly functionIds: readonly string[];
  readonly parentRequirementId: string | null;
  readonly childRequirementIds: readonly string[];
  readonly acceptanceCriteria: readonly string[];
  readonly verificationMethod: string | null;
  readonly validationStatus: ValidationStatus;
  readonly conflictIds: readonly string[];
  readonly riskIds: readonly string[];
  readonly costEstimate: Binary64Transport | null;
  readonly scheduleConstraint: string | null;
  readonly regulatoryRefs: readonly string[];
  readonly traceLinks: readonly TraceLink[];
  readonly supersededBy: string | null;
}

export function parseRequirement(value: unknown, at = "$"): Requirement {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "code", "kind", "statement", "rationale", "source", "stakeholderIds", "elementIds", "functionIds", "parentRequirementId", "childRequirementIds", "acceptanceCriteria", "verificationMethod", "validationStatus", "conflictIds", "riskIds", "costEstimate", "scheduleConstraint", "regulatoryRefs", "traceLinks", "supersededBy"]);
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
    kind: parseRequirementKind(row["kind"], `${at}.kind`),
    statement: parseTextField(row["statement"], `${at}.statement`),
    rationale: (row["rationale"] === null ? null : parseTextField(row["rationale"], `${at}.rationale`)),
    source: (row["source"] === null ? null : architectProgramSnapshotGuardString(row["source"], `${at}.source`)),
    stakeholderIds: architectProgramSnapshotGuardArray(row["stakeholderIds"], `${at}.stakeholderIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.stakeholderIds[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    functionIds: architectProgramSnapshotGuardArray(row["functionIds"], `${at}.functionIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.functionIds[${index}]`)),
    parentRequirementId: (row["parentRequirementId"] === null ? null : architectProgramSnapshotGuardString(row["parentRequirementId"], `${at}.parentRequirementId`)),
    childRequirementIds: architectProgramSnapshotGuardArray(row["childRequirementIds"], `${at}.childRequirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.childRequirementIds[${index}]`)),
    acceptanceCriteria: architectProgramSnapshotGuardArray(row["acceptanceCriteria"], `${at}.acceptanceCriteria`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.acceptanceCriteria[${index}]`)),
    verificationMethod: (row["verificationMethod"] === null ? null : architectProgramSnapshotGuardString(row["verificationMethod"], `${at}.verificationMethod`)),
    validationStatus: parseValidationStatus(row["validationStatus"], `${at}.validationStatus`),
    conflictIds: architectProgramSnapshotGuardArray(row["conflictIds"], `${at}.conflictIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.conflictIds[${index}]`)),
    riskIds: architectProgramSnapshotGuardArray(row["riskIds"], `${at}.riskIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.riskIds[${index}]`)),
    costEstimate: (row["costEstimate"] === null ? null : parseBinary64Transport(row["costEstimate"], `${at}.costEstimate`)),
    scheduleConstraint: (row["scheduleConstraint"] === null ? null : architectProgramSnapshotGuardString(row["scheduleConstraint"], `${at}.scheduleConstraint`)),
    regulatoryRefs: architectProgramSnapshotGuardArray(row["regulatoryRefs"], `${at}.regulatoryRefs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.regulatoryRefs[${index}]`)),
    traceLinks: architectProgramSnapshotGuardArray(row["traceLinks"], `${at}.traceLinks`).map((item, index) => parseTraceLink(item, `${at}.traceLinks[${index}]`)),
    supersededBy: (row["supersededBy"] === null ? null : architectProgramSnapshotGuardString(row["supersededBy"], `${at}.supersededBy`)),
  };
}

export interface Risk {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly riskStatement: TextField;
  readonly category: string;
  readonly probability: RiskLevel;
  readonly impact: RiskLevel;
  readonly riskScore: Binary64Transport | null;
  readonly causes: readonly string[];
  readonly effects: readonly string[];
  readonly affectedElementIds: readonly string[];
  readonly affectedRequirementIds: readonly string[];
  readonly mitigation: readonly string[];
  readonly contingency: readonly string[];
  readonly ownerId: string | null;
  readonly reviewDate: string | null;
  readonly triggerIndicators: readonly string[];
  readonly residualProbability: RiskLevel | null;
  readonly residualImpact: RiskLevel | null;
  readonly relatedConflictIds: readonly string[];
  readonly escalationPath: readonly string[];
  readonly monitoringPlan: string | null;
}

export function parseRisk(value: unknown, at = "$"): Risk {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "riskStatement", "category", "probability", "impact", "riskScore", "causes", "effects", "affectedElementIds", "affectedRequirementIds", "mitigation", "contingency", "ownerId", "reviewDate", "triggerIndicators", "residualProbability", "residualImpact", "relatedConflictIds", "escalationPath", "monitoringPlan"]);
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
    riskStatement: parseTextField(row["riskStatement"], `${at}.riskStatement`),
    category: architectProgramSnapshotGuardString(row["category"], `${at}.category`),
    probability: parseRiskLevel(row["probability"], `${at}.probability`),
    impact: parseRiskLevel(row["impact"], `${at}.impact`),
    riskScore: (row["riskScore"] === null ? null : parseBinary64Transport(row["riskScore"], `${at}.riskScore`)),
    causes: architectProgramSnapshotGuardArray(row["causes"], `${at}.causes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.causes[${index}]`)),
    effects: architectProgramSnapshotGuardArray(row["effects"], `${at}.effects`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.effects[${index}]`)),
    affectedElementIds: architectProgramSnapshotGuardArray(row["affectedElementIds"], `${at}.affectedElementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.affectedElementIds[${index}]`)),
    affectedRequirementIds: architectProgramSnapshotGuardArray(row["affectedRequirementIds"], `${at}.affectedRequirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.affectedRequirementIds[${index}]`)),
    mitigation: architectProgramSnapshotGuardArray(row["mitigation"], `${at}.mitigation`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.mitigation[${index}]`)),
    contingency: architectProgramSnapshotGuardArray(row["contingency"], `${at}.contingency`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.contingency[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    reviewDate: (row["reviewDate"] === null ? null : architectProgramSnapshotGuardString(row["reviewDate"], `${at}.reviewDate`)),
    triggerIndicators: architectProgramSnapshotGuardArray(row["triggerIndicators"], `${at}.triggerIndicators`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.triggerIndicators[${index}]`)),
    residualProbability: (row["residualProbability"] === null ? null : parseRiskLevel(row["residualProbability"], `${at}.residualProbability`)),
    residualImpact: (row["residualImpact"] === null ? null : parseRiskLevel(row["residualImpact"], `${at}.residualImpact`)),
    relatedConflictIds: architectProgramSnapshotGuardArray(row["relatedConflictIds"], `${at}.relatedConflictIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedConflictIds[${index}]`)),
    escalationPath: architectProgramSnapshotGuardArray(row["escalationPath"], `${at}.escalationPath`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.escalationPath[${index}]`)),
    monitoringPlan: (row["monitoringPlan"] === null ? null : architectProgramSnapshotGuardString(row["monitoringPlan"], `${at}.monitoringPlan`)),
  };
}

export interface Scenario {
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
  readonly hypothesis: TextField;
  readonly assumptions: readonly string[];
  readonly variables: readonly string[];
  readonly elementIds: readonly string[];
  readonly requirementIds: readonly string[];
  readonly growthPlanId: string | null;
  readonly probability: Binary64Transport | null;
  readonly impactSummary: TextField | null;
  readonly costDelta: Binary64Transport | null;
  readonly areaDelta: Binary64Transport | null;
  readonly headcountDelta: Binary64Transport | null;
  readonly scheduleDelta: string | null;
  readonly riskIds: readonly string[];
  readonly optionIds: readonly string[];
  readonly baseline: boolean;
  readonly preferred: boolean;
  readonly analysisIds: readonly string[];
  readonly ownerId: string | null;
}

export function parseScenario(value: unknown, at = "$"): Scenario {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "code", "hypothesis", "assumptions", "variables", "elementIds", "requirementIds", "growthPlanId", "probability", "impactSummary", "costDelta", "areaDelta", "headcountDelta", "scheduleDelta", "riskIds", "optionIds", "baseline", "preferred", "analysisIds", "ownerId"]);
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
    hypothesis: parseTextField(row["hypothesis"], `${at}.hypothesis`),
    assumptions: architectProgramSnapshotGuardArray(row["assumptions"], `${at}.assumptions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.assumptions[${index}]`)),
    variables: architectProgramSnapshotGuardArray(row["variables"], `${at}.variables`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.variables[${index}]`)),
    elementIds: architectProgramSnapshotGuardArray(row["elementIds"], `${at}.elementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.elementIds[${index}]`)),
    requirementIds: architectProgramSnapshotGuardArray(row["requirementIds"], `${at}.requirementIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.requirementIds[${index}]`)),
    growthPlanId: (row["growthPlanId"] === null ? null : architectProgramSnapshotGuardString(row["growthPlanId"], `${at}.growthPlanId`)),
    probability: (row["probability"] === null ? null : parseBinary64Transport(row["probability"], `${at}.probability`)),
    impactSummary: (row["impactSummary"] === null ? null : parseTextField(row["impactSummary"], `${at}.impactSummary`)),
    costDelta: (row["costDelta"] === null ? null : parseBinary64Transport(row["costDelta"], `${at}.costDelta`)),
    areaDelta: (row["areaDelta"] === null ? null : parseBinary64Transport(row["areaDelta"], `${at}.areaDelta`)),
    headcountDelta: (row["headcountDelta"] === null ? null : parseBinary64Transport(row["headcountDelta"], `${at}.headcountDelta`)),
    scheduleDelta: (row["scheduleDelta"] === null ? null : architectProgramSnapshotGuardString(row["scheduleDelta"], `${at}.scheduleDelta`)),
    riskIds: architectProgramSnapshotGuardArray(row["riskIds"], `${at}.riskIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.riskIds[${index}]`)),
    optionIds: architectProgramSnapshotGuardArray(row["optionIds"], `${at}.optionIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.optionIds[${index}]`)),
    baseline: architectProgramSnapshotGuardBoolean(row["baseline"], `${at}.baseline`),
    preferred: architectProgramSnapshotGuardBoolean(row["preferred"], `${at}.preferred`),
    analysisIds: architectProgramSnapshotGuardArray(row["analysisIds"], `${at}.analysisIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.analysisIds[${index}]`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
  };
}

export interface SearchFilter {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly filterName: string;
  readonly filterDescription: TextField | null;
  readonly keywords: readonly string[];
  readonly categories: readonly string[];
  readonly ownerIds: readonly string[];
  readonly statuses: readonly LifecycleStatus[];
  readonly priorities: readonly Priority[];
  readonly sources: readonly string[];
  readonly dateFrom: string | null;
  readonly dateTo: string | null;
  readonly entityKinds: readonly string[];
  readonly tagFilters: readonly string[];
  readonly sortField: string | null;
  readonly sortDirection: string | null;
  readonly isPublic: boolean;
  readonly createdBy: string | null;
  readonly lastUsed: string | null;
  readonly useCount: Unsigned64Transport;
  readonly pinned: boolean;
}

export function parseSearchFilter(value: unknown, at = "$"): SearchFilter {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "filterName", "filterDescription", "keywords", "categories", "ownerIds", "statuses", "priorities", "sources", "dateFrom", "dateTo", "entityKinds", "tagFilters", "sortField", "sortDirection", "isPublic", "createdBy", "lastUsed", "useCount", "pinned"]);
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
    filterName: architectProgramSnapshotGuardString(row["filterName"], `${at}.filterName`),
    filterDescription: (row["filterDescription"] === null ? null : parseTextField(row["filterDescription"], `${at}.filterDescription`)),
    keywords: architectProgramSnapshotGuardArray(row["keywords"], `${at}.keywords`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.keywords[${index}]`)),
    categories: architectProgramSnapshotGuardArray(row["categories"], `${at}.categories`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.categories[${index}]`)),
    ownerIds: architectProgramSnapshotGuardArray(row["ownerIds"], `${at}.ownerIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.ownerIds[${index}]`)),
    statuses: architectProgramSnapshotGuardArray(row["statuses"], `${at}.statuses`).map((item, index) => parseLifecycleStatus(item, `${at}.statuses[${index}]`)),
    priorities: architectProgramSnapshotGuardArray(row["priorities"], `${at}.priorities`).map((item, index) => parsePriority(item, `${at}.priorities[${index}]`)),
    sources: architectProgramSnapshotGuardArray(row["sources"], `${at}.sources`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.sources[${index}]`)),
    dateFrom: (row["dateFrom"] === null ? null : architectProgramSnapshotGuardString(row["dateFrom"], `${at}.dateFrom`)),
    dateTo: (row["dateTo"] === null ? null : architectProgramSnapshotGuardString(row["dateTo"], `${at}.dateTo`)),
    entityKinds: architectProgramSnapshotGuardArray(row["entityKinds"], `${at}.entityKinds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.entityKinds[${index}]`)),
    tagFilters: architectProgramSnapshotGuardArray(row["tagFilters"], `${at}.tagFilters`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.tagFilters[${index}]`)),
    sortField: (row["sortField"] === null ? null : architectProgramSnapshotGuardString(row["sortField"], `${at}.sortField`)),
    sortDirection: (row["sortDirection"] === null ? null : architectProgramSnapshotGuardString(row["sortDirection"], `${at}.sortDirection`)),
    isPublic: architectProgramSnapshotGuardBoolean(row["isPublic"], `${at}.isPublic`),
    createdBy: (row["createdBy"] === null ? null : architectProgramSnapshotGuardString(row["createdBy"], `${at}.createdBy`)),
    lastUsed: (row["lastUsed"] === null ? null : architectProgramSnapshotGuardString(row["lastUsed"], `${at}.lastUsed`)),
    useCount: parseUnsigned64Transport(row["useCount"], `${at}.useCount`),
    pinned: architectProgramSnapshotGuardBoolean(row["pinned"], `${at}.pinned`),
  };
}

export interface StatusRecord {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly subjectId: string;
  readonly subjectKind: string;
  readonly recordStatus: LifecycleStatus;
  readonly previousStatus: LifecycleStatus | null;
  readonly changedBy: string | null;
  readonly changedAt: string | null;
  readonly reason: TextField | null;
  readonly blockers: readonly string[];
  readonly nextActions: readonly string[];
  readonly dueDate: string | null;
  readonly progressPercent: Binary64Transport | null;
  readonly health: string | null;
  readonly escalationLevel: string | null;
  readonly relatedIssueIds: readonly string[];
  readonly relatedRiskIds: readonly string[];
  readonly milestoneId: string | null;
  readonly reportingPeriod: string | null;
  readonly statusNotes: readonly TaggedNote[];
}

export function parseStatusRecord(value: unknown, at = "$"): StatusRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "subjectId", "subjectKind", "recordStatus", "previousStatus", "changedBy", "changedAt", "reason", "blockers", "nextActions", "dueDate", "progressPercent", "health", "escalationLevel", "relatedIssueIds", "relatedRiskIds", "milestoneId", "reportingPeriod", "statusNotes"]);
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
    subjectId: architectProgramSnapshotGuardString(row["subjectId"], `${at}.subjectId`),
    subjectKind: architectProgramSnapshotGuardString(row["subjectKind"], `${at}.subjectKind`),
    recordStatus: parseLifecycleStatus(row["recordStatus"], `${at}.recordStatus`),
    previousStatus: (row["previousStatus"] === null ? null : parseLifecycleStatus(row["previousStatus"], `${at}.previousStatus`)),
    changedBy: (row["changedBy"] === null ? null : architectProgramSnapshotGuardString(row["changedBy"], `${at}.changedBy`)),
    changedAt: (row["changedAt"] === null ? null : architectProgramSnapshotGuardString(row["changedAt"], `${at}.changedAt`)),
    reason: (row["reason"] === null ? null : parseTextField(row["reason"], `${at}.reason`)),
    blockers: architectProgramSnapshotGuardArray(row["blockers"], `${at}.blockers`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.blockers[${index}]`)),
    nextActions: architectProgramSnapshotGuardArray(row["nextActions"], `${at}.nextActions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.nextActions[${index}]`)),
    dueDate: (row["dueDate"] === null ? null : architectProgramSnapshotGuardString(row["dueDate"], `${at}.dueDate`)),
    progressPercent: (row["progressPercent"] === null ? null : parseBinary64Transport(row["progressPercent"], `${at}.progressPercent`)),
    health: (row["health"] === null ? null : architectProgramSnapshotGuardString(row["health"], `${at}.health`)),
    escalationLevel: (row["escalationLevel"] === null ? null : architectProgramSnapshotGuardString(row["escalationLevel"], `${at}.escalationLevel`)),
    relatedIssueIds: architectProgramSnapshotGuardArray(row["relatedIssueIds"], `${at}.relatedIssueIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedIssueIds[${index}]`)),
    relatedRiskIds: architectProgramSnapshotGuardArray(row["relatedRiskIds"], `${at}.relatedRiskIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedRiskIds[${index}]`)),
    milestoneId: (row["milestoneId"] === null ? null : architectProgramSnapshotGuardString(row["milestoneId"], `${at}.milestoneId`)),
    reportingPeriod: (row["reportingPeriod"] === null ? null : architectProgramSnapshotGuardString(row["reportingPeriod"], `${at}.reportingPeriod`)),
    statusNotes: architectProgramSnapshotGuardArray(row["statusNotes"], `${at}.statusNotes`).map((item, index) => parseTaggedNote(item, `${at}.statusNotes[${index}]`)),
  };
}

export interface Survey {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly surveyType: string;
  readonly title: string;
  readonly objectives: readonly string[];
  readonly questions: readonly string[];
  readonly targetAudience: readonly string[];
  readonly distributionChannels: readonly string[];
  readonly launchDate: string | null;
  readonly closeDate: string | null;
  readonly responseCount: number;
  readonly responseRate: Binary64Transport | null;
  readonly findings: readonly string[];
  readonly themes: readonly string[];
  readonly recommendations: readonly string[];
  readonly confidentiality: string | null;
  readonly consentProcess: readonly string[];
  readonly analysisId: string | null;
  readonly workshopId: string | null;
  readonly ownerId: string | null;
  readonly surveyStatus: LifecycleStatus;
}

export function parseSurvey(value: unknown, at = "$"): Survey {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "surveyType", "title", "objectives", "questions", "targetAudience", "distributionChannels", "launchDate", "closeDate", "responseCount", "responseRate", "findings", "themes", "recommendations", "confidentiality", "consentProcess", "analysisId", "workshopId", "ownerId", "surveyStatus"]);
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
    surveyType: architectProgramSnapshotGuardString(row["surveyType"], `${at}.surveyType`),
    title: architectProgramSnapshotGuardString(row["title"], `${at}.title`),
    objectives: architectProgramSnapshotGuardArray(row["objectives"], `${at}.objectives`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.objectives[${index}]`)),
    questions: architectProgramSnapshotGuardArray(row["questions"], `${at}.questions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.questions[${index}]`)),
    targetAudience: architectProgramSnapshotGuardArray(row["targetAudience"], `${at}.targetAudience`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.targetAudience[${index}]`)),
    distributionChannels: architectProgramSnapshotGuardArray(row["distributionChannels"], `${at}.distributionChannels`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.distributionChannels[${index}]`)),
    launchDate: (row["launchDate"] === null ? null : architectProgramSnapshotGuardString(row["launchDate"], `${at}.launchDate`)),
    closeDate: (row["closeDate"] === null ? null : architectProgramSnapshotGuardString(row["closeDate"], `${at}.closeDate`)),
    responseCount: architectProgramSnapshotGuardInteger(row["responseCount"], `${at}.responseCount`, {"minimum": 0, "maximum": 4294967295}),
    responseRate: (row["responseRate"] === null ? null : parseBinary64Transport(row["responseRate"], `${at}.responseRate`)),
    findings: architectProgramSnapshotGuardArray(row["findings"], `${at}.findings`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.findings[${index}]`)),
    themes: architectProgramSnapshotGuardArray(row["themes"], `${at}.themes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.themes[${index}]`)),
    recommendations: architectProgramSnapshotGuardArray(row["recommendations"], `${at}.recommendations`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.recommendations[${index}]`)),
    confidentiality: (row["confidentiality"] === null ? null : architectProgramSnapshotGuardString(row["confidentiality"], `${at}.confidentiality`)),
    consentProcess: architectProgramSnapshotGuardArray(row["consentProcess"], `${at}.consentProcess`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.consentProcess[${index}]`)),
    analysisId: (row["analysisId"] === null ? null : architectProgramSnapshotGuardString(row["analysisId"], `${at}.analysisId`)),
    workshopId: (row["workshopId"] === null ? null : architectProgramSnapshotGuardString(row["workshopId"], `${at}.workshopId`)),
    ownerId: (row["ownerId"] === null ? null : architectProgramSnapshotGuardString(row["ownerId"], `${at}.ownerId`)),
    surveyStatus: parseLifecycleStatus(row["surveyStatus"], `${at}.surveyStatus`),
  };
}

export interface TemplateRecord {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly templateType: string;
  readonly sector: string | null;
  readonly projectType: string | null;
  readonly version: string;
  readonly contentRef: string | null;
  readonly entityKinds: readonly string[];
  readonly defaultFields: readonly string[];
  readonly checklists: readonly string[];
  readonly standards: readonly string[];
  readonly applicability: readonly string[];
  readonly authorId: string | null;
  readonly approvalStatus: ValidationStatus;
  readonly usageCount: Unsigned64Transport;
  readonly lastApplied: string | null;
  readonly customizationNotes: readonly string[];
  readonly relatedKnowledgeIds: readonly string[];
  readonly benchmarkIds: readonly string[];
  readonly license: string | null;
  readonly sourceOrganization: string | null;
}

export function parseTemplateRecord(value: unknown, at = "$"): TemplateRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "templateType", "sector", "projectType", "version", "contentRef", "entityKinds", "defaultFields", "checklists", "standards", "applicability", "authorId", "approvalStatus", "usageCount", "lastApplied", "customizationNotes", "relatedKnowledgeIds", "benchmarkIds", "license", "sourceOrganization"]);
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
    templateType: architectProgramSnapshotGuardString(row["templateType"], `${at}.templateType`),
    sector: (row["sector"] === null ? null : architectProgramSnapshotGuardString(row["sector"], `${at}.sector`)),
    projectType: (row["projectType"] === null ? null : architectProgramSnapshotGuardString(row["projectType"], `${at}.projectType`)),
    version: architectProgramSnapshotGuardString(row["version"], `${at}.version`),
    contentRef: (row["contentRef"] === null ? null : architectProgramSnapshotGuardString(row["contentRef"], `${at}.contentRef`)),
    entityKinds: architectProgramSnapshotGuardArray(row["entityKinds"], `${at}.entityKinds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.entityKinds[${index}]`)),
    defaultFields: architectProgramSnapshotGuardArray(row["defaultFields"], `${at}.defaultFields`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.defaultFields[${index}]`)),
    checklists: architectProgramSnapshotGuardArray(row["checklists"], `${at}.checklists`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.checklists[${index}]`)),
    standards: architectProgramSnapshotGuardArray(row["standards"], `${at}.standards`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.standards[${index}]`)),
    applicability: architectProgramSnapshotGuardArray(row["applicability"], `${at}.applicability`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.applicability[${index}]`)),
    authorId: (row["authorId"] === null ? null : architectProgramSnapshotGuardString(row["authorId"], `${at}.authorId`)),
    approvalStatus: parseValidationStatus(row["approvalStatus"], `${at}.approvalStatus`),
    usageCount: parseUnsigned64Transport(row["usageCount"], `${at}.usageCount`),
    lastApplied: (row["lastApplied"] === null ? null : architectProgramSnapshotGuardString(row["lastApplied"], `${at}.lastApplied`)),
    customizationNotes: architectProgramSnapshotGuardArray(row["customizationNotes"], `${at}.customizationNotes`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.customizationNotes[${index}]`)),
    relatedKnowledgeIds: architectProgramSnapshotGuardArray(row["relatedKnowledgeIds"], `${at}.relatedKnowledgeIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.relatedKnowledgeIds[${index}]`)),
    benchmarkIds: architectProgramSnapshotGuardArray(row["benchmarkIds"], `${at}.benchmarkIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.benchmarkIds[${index}]`)),
    license: (row["license"] === null ? null : architectProgramSnapshotGuardString(row["license"], `${at}.license`)),
    sourceOrganization: (row["sourceOrganization"] === null ? null : architectProgramSnapshotGuardString(row["sourceOrganization"], `${at}.sourceOrganization`)),
  };
}

export interface TraceLink {
  readonly id: string;
  readonly fromId: string;
  readonly toId: string;
  readonly kind: TraceKind;
  readonly label?: string;
}

export function parseTraceLink(value: unknown, at = "$"): TraceLink {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "fromId", "toId", "kind", "label"]);
  return {
    id: architectProgramSnapshotGuardString(row["id"], `${at}.id`),
    fromId: architectProgramSnapshotGuardString(row["fromId"], `${at}.fromId`),
    toId: architectProgramSnapshotGuardString(row["toId"], `${at}.toId`),
    kind: parseTraceKind(row["kind"], `${at}.kind`),
    label: row["label"] === undefined ? undefined : architectProgramSnapshotGuardString(row["label"], `${at}.label`),
  };
}

export interface ValidationRecord {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly subjectId: string;
  readonly subjectKind: string;
  readonly validationType: string;
  readonly method: string | null;
  readonly criteria: readonly string[];
  readonly result: ValidationStatus;
  readonly evidence: readonly string[];
  readonly validatorIds: readonly string[];
  readonly validationDate: string | null;
  readonly nextReviewDate: string | null;
  readonly findings: readonly string[];
  readonly nonConformities: readonly string[];
  readonly correctiveActions: readonly string[];
  readonly waivers: readonly string[];
  readonly standards: readonly string[];
  readonly traceLinks: readonly TraceLink[];
  readonly reportId: string | null;
  readonly confidenceLevel: string | null;
  readonly validationNotes: readonly TaggedNote[];
}

export function parseValidationRecord(value: unknown, at = "$"): ValidationRecord {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "subjectId", "subjectKind", "validationType", "method", "criteria", "result", "evidence", "validatorIds", "validationDate", "nextReviewDate", "findings", "nonConformities", "correctiveActions", "waivers", "standards", "traceLinks", "reportId", "confidenceLevel", "validationNotes"]);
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
    subjectId: architectProgramSnapshotGuardString(row["subjectId"], `${at}.subjectId`),
    subjectKind: architectProgramSnapshotGuardString(row["subjectKind"], `${at}.subjectKind`),
    validationType: architectProgramSnapshotGuardString(row["validationType"], `${at}.validationType`),
    method: (row["method"] === null ? null : architectProgramSnapshotGuardString(row["method"], `${at}.method`)),
    criteria: architectProgramSnapshotGuardArray(row["criteria"], `${at}.criteria`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.criteria[${index}]`)),
    result: parseValidationStatus(row["result"], `${at}.result`),
    evidence: architectProgramSnapshotGuardArray(row["evidence"], `${at}.evidence`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.evidence[${index}]`)),
    validatorIds: architectProgramSnapshotGuardArray(row["validatorIds"], `${at}.validatorIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.validatorIds[${index}]`)),
    validationDate: (row["validationDate"] === null ? null : architectProgramSnapshotGuardString(row["validationDate"], `${at}.validationDate`)),
    nextReviewDate: (row["nextReviewDate"] === null ? null : architectProgramSnapshotGuardString(row["nextReviewDate"], `${at}.nextReviewDate`)),
    findings: architectProgramSnapshotGuardArray(row["findings"], `${at}.findings`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.findings[${index}]`)),
    nonConformities: architectProgramSnapshotGuardArray(row["nonConformities"], `${at}.nonConformities`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.nonConformities[${index}]`)),
    correctiveActions: architectProgramSnapshotGuardArray(row["correctiveActions"], `${at}.correctiveActions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.correctiveActions[${index}]`)),
    waivers: architectProgramSnapshotGuardArray(row["waivers"], `${at}.waivers`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.waivers[${index}]`)),
    standards: architectProgramSnapshotGuardArray(row["standards"], `${at}.standards`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.standards[${index}]`)),
    traceLinks: architectProgramSnapshotGuardArray(row["traceLinks"], `${at}.traceLinks`).map((item, index) => parseTraceLink(item, `${at}.traceLinks[${index}]`)),
    reportId: (row["reportId"] === null ? null : architectProgramSnapshotGuardString(row["reportId"], `${at}.reportId`)),
    confidenceLevel: (row["confidenceLevel"] === null ? null : architectProgramSnapshotGuardString(row["confidenceLevel"], `${at}.confidenceLevel`)),
    validationNotes: architectProgramSnapshotGuardArray(row["validationNotes"], `${at}.validationNotes`).map((item, index) => parseTaggedNote(item, `${at}.validationNotes[${index}]`)),
  };
}

export interface Workshop {
  readonly id: string;
  readonly name: string;
  readonly description?: TextField;
  readonly status: LifecycleStatus;
  readonly priority: Priority;
  readonly ownership: Ownership;
  readonly tags?: readonly string[];
  readonly notes?: readonly TaggedNote[];
  readonly timestamps: TimestampMeta;
  readonly workshopType: string;
  readonly objectives: readonly string[];
  readonly agenda: readonly string[];
  readonly facilitatorId: string | null;
  readonly participants: readonly string[];
  readonly scheduledStart: string | null;
  readonly scheduledEnd: string | null;
  readonly location: string | null;
  readonly materials: readonly string[];
  readonly methods: readonly string[];
  readonly outputs: readonly string[];
  readonly decisions: readonly string[];
  readonly issues: readonly string[];
  readonly followUpActions: readonly string[];
  readonly feedback: readonly TaggedNote[];
  readonly recordingRef: string | null;
  readonly budget: Binary64Transport | null;
  readonly workshopStatus: LifecycleStatus;
  readonly surveyIds: readonly string[];
}

export function parseWorkshop(value: unknown, at = "$"): Workshop {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, ["id", "name", "description", "status", "priority", "ownership", "tags", "notes", "timestamps", "workshopType", "objectives", "agenda", "facilitatorId", "participants", "scheduledStart", "scheduledEnd", "location", "materials", "methods", "outputs", "decisions", "issues", "followUpActions", "feedback", "recordingRef", "budget", "workshopStatus", "surveyIds"]);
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
    workshopType: architectProgramSnapshotGuardString(row["workshopType"], `${at}.workshopType`),
    objectives: architectProgramSnapshotGuardArray(row["objectives"], `${at}.objectives`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.objectives[${index}]`)),
    agenda: architectProgramSnapshotGuardArray(row["agenda"], `${at}.agenda`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.agenda[${index}]`)),
    facilitatorId: (row["facilitatorId"] === null ? null : architectProgramSnapshotGuardString(row["facilitatorId"], `${at}.facilitatorId`)),
    participants: architectProgramSnapshotGuardArray(row["participants"], `${at}.participants`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.participants[${index}]`)),
    scheduledStart: (row["scheduledStart"] === null ? null : architectProgramSnapshotGuardString(row["scheduledStart"], `${at}.scheduledStart`)),
    scheduledEnd: (row["scheduledEnd"] === null ? null : architectProgramSnapshotGuardString(row["scheduledEnd"], `${at}.scheduledEnd`)),
    location: (row["location"] === null ? null : architectProgramSnapshotGuardString(row["location"], `${at}.location`)),
    materials: architectProgramSnapshotGuardArray(row["materials"], `${at}.materials`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.materials[${index}]`)),
    methods: architectProgramSnapshotGuardArray(row["methods"], `${at}.methods`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.methods[${index}]`)),
    outputs: architectProgramSnapshotGuardArray(row["outputs"], `${at}.outputs`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.outputs[${index}]`)),
    decisions: architectProgramSnapshotGuardArray(row["decisions"], `${at}.decisions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.decisions[${index}]`)),
    issues: architectProgramSnapshotGuardArray(row["issues"], `${at}.issues`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.issues[${index}]`)),
    followUpActions: architectProgramSnapshotGuardArray(row["followUpActions"], `${at}.followUpActions`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.followUpActions[${index}]`)),
    feedback: architectProgramSnapshotGuardArray(row["feedback"], `${at}.feedback`).map((item, index) => parseTaggedNote(item, `${at}.feedback[${index}]`)),
    recordingRef: (row["recordingRef"] === null ? null : architectProgramSnapshotGuardString(row["recordingRef"], `${at}.recordingRef`)),
    budget: (row["budget"] === null ? null : parseBinary64Transport(row["budget"], `${at}.budget`)),
    workshopStatus: parseLifecycleStatus(row["workshopStatus"], `${at}.workshopStatus`),
    surveyIds: architectProgramSnapshotGuardArray(row["surveyIds"], `${at}.surveyIds`).map((item, index) => architectProgramSnapshotGuardString(item, `${at}.surveyIds[${index}]`)),
  };
}
