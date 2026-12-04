/** 🗂️ ProgramSnapshot diff schema: the parsers of the governance record registers (risks to benchmarks). */
import { architectProgramDiffGuardArray, architectProgramDiffGuardClosed, architectProgramDiffGuardInteger, architectProgramDiffGuardObject, architectProgramDiffGuardString } from "../🛡️guard/🟦️.ts";
import type { GovernanceEdit, ProgramAnalysesDelta, ProgramApprovalsDelta, ProgramArtifactsDelta, ProgramAssumptionsDelta, ProgramAuditEventsDelta, ProgramBenchmarksDelta, ProgramChangesDelta, ProgramCollaborationDelta, ProgramComplianceRecordsDelta, ProgramConflictsDelta, ProgramConstraintsDelta, ProgramDecisionsDelta, ProgramIssuesDelta, ProgramKnowledgeDelta, ProgramMeetingsDelta, ProgramMetaEdit, ProgramOptionsDelta, ProgramPerformanceDelta, ProgramPrioritiesDelta, ProgramQualityDelta, ProgramReportsDelta, ProgramRequirementsDelta, ProgramRisksDelta, ProgramScenariosDelta, ProgramSearchFiltersDelta, ProgramStatusRecordsDelta, ProgramSurveysDelta, ProgramTemplatesDelta, ProgramTracesDelta, ProgramValidationsDelta, ProgramWorkshopsDelta, ProjectDefinitionEdit } from "../🗃️deltas-records/🟦️.ts";
import { parseAnalysisRecord, parseApprovalRecord, parseArtifactRecord, parseAssumption, parseAuditEvent, parseChangeRecord, parseCollaborationRecord, parseComplianceRecord, parseConflict, parseConstraintRecord, parseDecision, parseGovernance, parseIssue, parseMeetingRecord, parseOptionEvaluation, parsePerformanceCriterion, parsePriorityRecord, parseProgramMeta, parseProjectDefinition, parseQualityRecord, parseReportRecord, parseRequirement, parseRisk, parseScenario, parseSearchFilter, parseStatusRecord, parseSurvey, parseTemplateRecord, parseTraceLink, parseValidationRecord, parseWorkshop } from "../../🟦️.ts";
import type { ProgramBenchmarksInsertion, ProgramKnowledgeInsertion } from "../🗃️deltas-records/🟦️.ts";
import { parseBenchmarkRecord, parseKnowledgeRecord } from "../../🟦️.ts";

export type AnalysisRecordPatch = Readonly<Record<string, unknown>>;

export function parseAnalysisRecordPatch(value: unknown, at = "$"): AnalysisRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type ApprovalRecordPatch = Readonly<Record<string, unknown>>;

export function parseApprovalRecordPatch(value: unknown, at = "$"): ApprovalRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type ArtifactRecordPatch = Readonly<Record<string, unknown>>;

export function parseArtifactRecordPatch(value: unknown, at = "$"): ArtifactRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type AssumptionPatch = Readonly<Record<string, unknown>>;

export function parseAssumptionPatch(value: unknown, at = "$"): AssumptionPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type AuditEventPatch = Readonly<Record<string, unknown>>;

export function parseAuditEventPatch(value: unknown, at = "$"): AuditEventPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type BenchmarkRecordPatch = Readonly<Record<string, unknown>>;

export function parseBenchmarkRecordPatch(value: unknown, at = "$"): BenchmarkRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type ChangeRecordPatch = Readonly<Record<string, unknown>>;

export function parseChangeRecordPatch(value: unknown, at = "$"): ChangeRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type CollaborationRecordPatch = Readonly<Record<string, unknown>>;

export function parseCollaborationRecordPatch(value: unknown, at = "$"): CollaborationRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type ComplianceRecordPatch = Readonly<Record<string, unknown>>;

export function parseComplianceRecordPatch(value: unknown, at = "$"): ComplianceRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type ConflictPatch = Readonly<Record<string, unknown>>;

export function parseConflictPatch(value: unknown, at = "$"): ConflictPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type ConstraintRecordPatch = Readonly<Record<string, unknown>>;

export function parseConstraintRecordPatch(value: unknown, at = "$"): ConstraintRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type DecisionPatch = Readonly<Record<string, unknown>>;

export function parseDecisionPatch(value: unknown, at = "$"): DecisionPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export function parseGovernanceEdit(value: unknown, at = "$"): GovernanceEdit {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["set", "patch"]);
  return {
    set: (row["set"] === null ? null : parseGovernance(row["set"], `${at}.set`)),
    patch: (row["patch"] === null ? null : parseGovernancePatch(row["patch"], `${at}.patch`)),
  };
}

export type GovernancePatch = Readonly<Record<string, unknown>>;

export function parseGovernancePatch(value: unknown, at = "$"): GovernancePatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type IssuePatch = Readonly<Record<string, unknown>>;

export function parseIssuePatch(value: unknown, at = "$"): IssuePatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type KnowledgeRecordPatch = Readonly<Record<string, unknown>>;

export function parseKnowledgeRecordPatch(value: unknown, at = "$"): KnowledgeRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type MeetingRecordPatch = Readonly<Record<string, unknown>>;

export function parseMeetingRecordPatch(value: unknown, at = "$"): MeetingRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type OptionEvaluationPatch = Readonly<Record<string, unknown>>;

export function parseOptionEvaluationPatch(value: unknown, at = "$"): OptionEvaluationPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type PerformanceCriterionPatch = Readonly<Record<string, unknown>>;

export function parsePerformanceCriterionPatch(value: unknown, at = "$"): PerformanceCriterionPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type PriorityRecordPatch = Readonly<Record<string, unknown>>;

export function parsePriorityRecordPatch(value: unknown, at = "$"): PriorityRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export function parseProgramAnalysesDelta(value: unknown, at = "$"): ProgramAnalysesDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramAnalysesRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramAnalysesInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramAnalysesRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramAnalysesPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramAnalysesInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").AnalysisRecord;
}

export function parseProgramAnalysesInsertion(value: unknown, at = "$"): ProgramAnalysesInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseAnalysisRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramAnalysesPatchEntry {
  readonly id: string;
  readonly patch: AnalysisRecordPatch;
}

export function parseProgramAnalysesPatchEntry(value: unknown, at = "$"): ProgramAnalysesPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseAnalysisRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramAnalysesRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramAnalysesRelocation(value: unknown, at = "$"): ProgramAnalysesRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramAnalysesRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramAnalysesRemoval(value: unknown, at = "$"): ProgramAnalysesRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramApprovalsDelta(value: unknown, at = "$"): ProgramApprovalsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramApprovalsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramApprovalsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramApprovalsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramApprovalsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramApprovalsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").ApprovalRecord;
}

export function parseProgramApprovalsInsertion(value: unknown, at = "$"): ProgramApprovalsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseApprovalRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramApprovalsPatchEntry {
  readonly id: string;
  readonly patch: ApprovalRecordPatch;
}

export function parseProgramApprovalsPatchEntry(value: unknown, at = "$"): ProgramApprovalsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseApprovalRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramApprovalsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramApprovalsRelocation(value: unknown, at = "$"): ProgramApprovalsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramApprovalsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramApprovalsRemoval(value: unknown, at = "$"): ProgramApprovalsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramArtifactsDelta(value: unknown, at = "$"): ProgramArtifactsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramArtifactsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramArtifactsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramArtifactsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramArtifactsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramArtifactsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").ArtifactRecord;
}

export function parseProgramArtifactsInsertion(value: unknown, at = "$"): ProgramArtifactsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseArtifactRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramArtifactsPatchEntry {
  readonly id: string;
  readonly patch: ArtifactRecordPatch;
}

export function parseProgramArtifactsPatchEntry(value: unknown, at = "$"): ProgramArtifactsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseArtifactRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramArtifactsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramArtifactsRelocation(value: unknown, at = "$"): ProgramArtifactsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramArtifactsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramArtifactsRemoval(value: unknown, at = "$"): ProgramArtifactsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramAssumptionsDelta(value: unknown, at = "$"): ProgramAssumptionsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramAssumptionsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramAssumptionsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramAssumptionsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramAssumptionsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramAssumptionsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Assumption;
}

export function parseProgramAssumptionsInsertion(value: unknown, at = "$"): ProgramAssumptionsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseAssumption(row["row"], `${at}.row`),
  };
}

export interface ProgramAssumptionsPatchEntry {
  readonly id: string;
  readonly patch: AssumptionPatch;
}

export function parseProgramAssumptionsPatchEntry(value: unknown, at = "$"): ProgramAssumptionsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseAssumptionPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramAssumptionsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramAssumptionsRelocation(value: unknown, at = "$"): ProgramAssumptionsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramAssumptionsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramAssumptionsRemoval(value: unknown, at = "$"): ProgramAssumptionsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramAuditEventsDelta(value: unknown, at = "$"): ProgramAuditEventsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramAuditEventsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramAuditEventsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramAuditEventsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramAuditEventsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramAuditEventsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").AuditEvent;
}

export function parseProgramAuditEventsInsertion(value: unknown, at = "$"): ProgramAuditEventsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseAuditEvent(row["row"], `${at}.row`),
  };
}

export interface ProgramAuditEventsPatchEntry {
  readonly id: string;
  readonly patch: AuditEventPatch;
}

export function parseProgramAuditEventsPatchEntry(value: unknown, at = "$"): ProgramAuditEventsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseAuditEventPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramAuditEventsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramAuditEventsRelocation(value: unknown, at = "$"): ProgramAuditEventsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramAuditEventsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramAuditEventsRemoval(value: unknown, at = "$"): ProgramAuditEventsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramBenchmarksDelta(value: unknown, at = "$"): ProgramBenchmarksDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramBenchmarksRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramBenchmarksInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramBenchmarksRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramBenchmarksPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export function parseProgramBenchmarksInsertion(value: unknown, at = "$"): ProgramBenchmarksInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseBenchmarkRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramBenchmarksPatchEntry {
  readonly id: string;
  readonly patch: BenchmarkRecordPatch;
}

export function parseProgramBenchmarksPatchEntry(value: unknown, at = "$"): ProgramBenchmarksPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseBenchmarkRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramBenchmarksRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramBenchmarksRelocation(value: unknown, at = "$"): ProgramBenchmarksRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramBenchmarksRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramBenchmarksRemoval(value: unknown, at = "$"): ProgramBenchmarksRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramChangesDelta(value: unknown, at = "$"): ProgramChangesDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramChangesRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramChangesInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramChangesRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramChangesPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramChangesInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").ChangeRecord;
}

export function parseProgramChangesInsertion(value: unknown, at = "$"): ProgramChangesInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseChangeRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramChangesPatchEntry {
  readonly id: string;
  readonly patch: ChangeRecordPatch;
}

export function parseProgramChangesPatchEntry(value: unknown, at = "$"): ProgramChangesPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseChangeRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramChangesRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramChangesRelocation(value: unknown, at = "$"): ProgramChangesRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramChangesRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramChangesRemoval(value: unknown, at = "$"): ProgramChangesRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramCollaborationDelta(value: unknown, at = "$"): ProgramCollaborationDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramCollaborationRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramCollaborationInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramCollaborationRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramCollaborationPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramCollaborationInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").CollaborationRecord;
}

export function parseProgramCollaborationInsertion(value: unknown, at = "$"): ProgramCollaborationInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseCollaborationRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramCollaborationPatchEntry {
  readonly id: string;
  readonly patch: CollaborationRecordPatch;
}

export function parseProgramCollaborationPatchEntry(value: unknown, at = "$"): ProgramCollaborationPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseCollaborationRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramCollaborationRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramCollaborationRelocation(value: unknown, at = "$"): ProgramCollaborationRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramCollaborationRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramCollaborationRemoval(value: unknown, at = "$"): ProgramCollaborationRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramComplianceRecordsDelta(value: unknown, at = "$"): ProgramComplianceRecordsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramComplianceRecordsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramComplianceRecordsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramComplianceRecordsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramComplianceRecordsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramComplianceRecordsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").ComplianceRecord;
}

export function parseProgramComplianceRecordsInsertion(value: unknown, at = "$"): ProgramComplianceRecordsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseComplianceRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramComplianceRecordsPatchEntry {
  readonly id: string;
  readonly patch: ComplianceRecordPatch;
}

export function parseProgramComplianceRecordsPatchEntry(value: unknown, at = "$"): ProgramComplianceRecordsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseComplianceRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramComplianceRecordsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramComplianceRecordsRelocation(value: unknown, at = "$"): ProgramComplianceRecordsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramComplianceRecordsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramComplianceRecordsRemoval(value: unknown, at = "$"): ProgramComplianceRecordsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramConflictsDelta(value: unknown, at = "$"): ProgramConflictsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramConflictsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramConflictsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramConflictsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramConflictsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramConflictsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Conflict;
}

export function parseProgramConflictsInsertion(value: unknown, at = "$"): ProgramConflictsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseConflict(row["row"], `${at}.row`),
  };
}

export interface ProgramConflictsPatchEntry {
  readonly id: string;
  readonly patch: ConflictPatch;
}

export function parseProgramConflictsPatchEntry(value: unknown, at = "$"): ProgramConflictsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseConflictPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramConflictsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramConflictsRelocation(value: unknown, at = "$"): ProgramConflictsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramConflictsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramConflictsRemoval(value: unknown, at = "$"): ProgramConflictsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramConstraintsDelta(value: unknown, at = "$"): ProgramConstraintsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramConstraintsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramConstraintsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramConstraintsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramConstraintsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramConstraintsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").ConstraintRecord;
}

export function parseProgramConstraintsInsertion(value: unknown, at = "$"): ProgramConstraintsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseConstraintRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramConstraintsPatchEntry {
  readonly id: string;
  readonly patch: ConstraintRecordPatch;
}

export function parseProgramConstraintsPatchEntry(value: unknown, at = "$"): ProgramConstraintsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseConstraintRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramConstraintsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramConstraintsRelocation(value: unknown, at = "$"): ProgramConstraintsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramConstraintsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramConstraintsRemoval(value: unknown, at = "$"): ProgramConstraintsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramDecisionsDelta(value: unknown, at = "$"): ProgramDecisionsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramDecisionsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramDecisionsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramDecisionsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramDecisionsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramDecisionsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Decision;
}

export function parseProgramDecisionsInsertion(value: unknown, at = "$"): ProgramDecisionsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseDecision(row["row"], `${at}.row`),
  };
}

export interface ProgramDecisionsPatchEntry {
  readonly id: string;
  readonly patch: DecisionPatch;
}

export function parseProgramDecisionsPatchEntry(value: unknown, at = "$"): ProgramDecisionsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseDecisionPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramDecisionsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramDecisionsRelocation(value: unknown, at = "$"): ProgramDecisionsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramDecisionsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramDecisionsRemoval(value: unknown, at = "$"): ProgramDecisionsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramIssuesDelta(value: unknown, at = "$"): ProgramIssuesDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramIssuesRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramIssuesInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramIssuesRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramIssuesPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramIssuesInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Issue;
}

export function parseProgramIssuesInsertion(value: unknown, at = "$"): ProgramIssuesInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseIssue(row["row"], `${at}.row`),
  };
}

export interface ProgramIssuesPatchEntry {
  readonly id: string;
  readonly patch: IssuePatch;
}

export function parseProgramIssuesPatchEntry(value: unknown, at = "$"): ProgramIssuesPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseIssuePatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramIssuesRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramIssuesRelocation(value: unknown, at = "$"): ProgramIssuesRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramIssuesRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramIssuesRemoval(value: unknown, at = "$"): ProgramIssuesRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramKnowledgeDelta(value: unknown, at = "$"): ProgramKnowledgeDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramKnowledgeRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramKnowledgeInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramKnowledgeRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramKnowledgePatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export function parseProgramKnowledgeInsertion(value: unknown, at = "$"): ProgramKnowledgeInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseKnowledgeRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramKnowledgePatchEntry {
  readonly id: string;
  readonly patch: KnowledgeRecordPatch;
}

export function parseProgramKnowledgePatchEntry(value: unknown, at = "$"): ProgramKnowledgePatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseKnowledgeRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramKnowledgeRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramKnowledgeRelocation(value: unknown, at = "$"): ProgramKnowledgeRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramKnowledgeRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramKnowledgeRemoval(value: unknown, at = "$"): ProgramKnowledgeRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramMeetingsDelta(value: unknown, at = "$"): ProgramMeetingsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramMeetingsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramMeetingsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramMeetingsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramMeetingsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramMeetingsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").MeetingRecord;
}

export function parseProgramMeetingsInsertion(value: unknown, at = "$"): ProgramMeetingsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseMeetingRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramMeetingsPatchEntry {
  readonly id: string;
  readonly patch: MeetingRecordPatch;
}

export function parseProgramMeetingsPatchEntry(value: unknown, at = "$"): ProgramMeetingsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseMeetingRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramMeetingsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramMeetingsRelocation(value: unknown, at = "$"): ProgramMeetingsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramMeetingsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramMeetingsRemoval(value: unknown, at = "$"): ProgramMeetingsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramMetaEdit(value: unknown, at = "$"): ProgramMetaEdit {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["set", "patch"]);
  return {
    set: (row["set"] === null ? null : parseProgramMeta(row["set"], `${at}.set`)),
    patch: (row["patch"] === null ? null : parseProgramMetaPatch(row["patch"], `${at}.patch`)),
  };
}

export type ProgramMetaPatch = Readonly<Record<string, unknown>>;

export function parseProgramMetaPatch(value: unknown, at = "$"): ProgramMetaPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export function parseProgramOptionsDelta(value: unknown, at = "$"): ProgramOptionsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramOptionsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramOptionsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramOptionsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramOptionsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramOptionsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").OptionEvaluation;
}

export function parseProgramOptionsInsertion(value: unknown, at = "$"): ProgramOptionsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseOptionEvaluation(row["row"], `${at}.row`),
  };
}

export interface ProgramOptionsPatchEntry {
  readonly id: string;
  readonly patch: OptionEvaluationPatch;
}

export function parseProgramOptionsPatchEntry(value: unknown, at = "$"): ProgramOptionsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseOptionEvaluationPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramOptionsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramOptionsRelocation(value: unknown, at = "$"): ProgramOptionsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramOptionsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramOptionsRemoval(value: unknown, at = "$"): ProgramOptionsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramPerformanceDelta(value: unknown, at = "$"): ProgramPerformanceDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramPerformanceRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramPerformanceInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramPerformanceRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramPerformancePatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramPerformanceInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").PerformanceCriterion;
}

export function parseProgramPerformanceInsertion(value: unknown, at = "$"): ProgramPerformanceInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parsePerformanceCriterion(row["row"], `${at}.row`),
  };
}

export interface ProgramPerformancePatchEntry {
  readonly id: string;
  readonly patch: PerformanceCriterionPatch;
}

export function parseProgramPerformancePatchEntry(value: unknown, at = "$"): ProgramPerformancePatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parsePerformanceCriterionPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramPerformanceRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramPerformanceRelocation(value: unknown, at = "$"): ProgramPerformanceRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramPerformanceRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramPerformanceRemoval(value: unknown, at = "$"): ProgramPerformanceRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramPrioritiesDelta(value: unknown, at = "$"): ProgramPrioritiesDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramPrioritiesRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramPrioritiesInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramPrioritiesRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramPrioritiesPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramPrioritiesInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").PriorityRecord;
}

export function parseProgramPrioritiesInsertion(value: unknown, at = "$"): ProgramPrioritiesInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parsePriorityRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramPrioritiesPatchEntry {
  readonly id: string;
  readonly patch: PriorityRecordPatch;
}

export function parseProgramPrioritiesPatchEntry(value: unknown, at = "$"): ProgramPrioritiesPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parsePriorityRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramPrioritiesRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramPrioritiesRelocation(value: unknown, at = "$"): ProgramPrioritiesRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramPrioritiesRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramPrioritiesRemoval(value: unknown, at = "$"): ProgramPrioritiesRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramQualityDelta(value: unknown, at = "$"): ProgramQualityDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramQualityRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramQualityInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramQualityRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramQualityPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramQualityInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").QualityRecord;
}

export function parseProgramQualityInsertion(value: unknown, at = "$"): ProgramQualityInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseQualityRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramQualityPatchEntry {
  readonly id: string;
  readonly patch: QualityRecordPatch;
}

export function parseProgramQualityPatchEntry(value: unknown, at = "$"): ProgramQualityPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseQualityRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramQualityRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramQualityRelocation(value: unknown, at = "$"): ProgramQualityRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramQualityRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramQualityRemoval(value: unknown, at = "$"): ProgramQualityRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramReportsDelta(value: unknown, at = "$"): ProgramReportsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramReportsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramReportsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramReportsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramReportsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramReportsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").ReportRecord;
}

export function parseProgramReportsInsertion(value: unknown, at = "$"): ProgramReportsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseReportRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramReportsPatchEntry {
  readonly id: string;
  readonly patch: ReportRecordPatch;
}

export function parseProgramReportsPatchEntry(value: unknown, at = "$"): ProgramReportsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseReportRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramReportsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramReportsRelocation(value: unknown, at = "$"): ProgramReportsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramReportsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramReportsRemoval(value: unknown, at = "$"): ProgramReportsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramRequirementsDelta(value: unknown, at = "$"): ProgramRequirementsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramRequirementsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramRequirementsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramRequirementsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramRequirementsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramRequirementsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Requirement;
}

export function parseProgramRequirementsInsertion(value: unknown, at = "$"): ProgramRequirementsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramRequirementsPatchEntry {
  readonly id: string;
  readonly patch: RequirementPatch;
}

export function parseProgramRequirementsPatchEntry(value: unknown, at = "$"): ProgramRequirementsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramRequirementsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramRequirementsRelocation(value: unknown, at = "$"): ProgramRequirementsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramRequirementsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramRequirementsRemoval(value: unknown, at = "$"): ProgramRequirementsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramRisksDelta(value: unknown, at = "$"): ProgramRisksDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramRisksRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramRisksInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramRisksRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramRisksPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramRisksInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Risk;
}

export function parseProgramRisksInsertion(value: unknown, at = "$"): ProgramRisksInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseRisk(row["row"], `${at}.row`),
  };
}

export interface ProgramRisksPatchEntry {
  readonly id: string;
  readonly patch: RiskPatch;
}

export function parseProgramRisksPatchEntry(value: unknown, at = "$"): ProgramRisksPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseRiskPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramRisksRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramRisksRelocation(value: unknown, at = "$"): ProgramRisksRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramRisksRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramRisksRemoval(value: unknown, at = "$"): ProgramRisksRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramScenariosDelta(value: unknown, at = "$"): ProgramScenariosDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramScenariosRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramScenariosInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramScenariosRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramScenariosPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramScenariosInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Scenario;
}

export function parseProgramScenariosInsertion(value: unknown, at = "$"): ProgramScenariosInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseScenario(row["row"], `${at}.row`),
  };
}

export interface ProgramScenariosPatchEntry {
  readonly id: string;
  readonly patch: ScenarioPatch;
}

export function parseProgramScenariosPatchEntry(value: unknown, at = "$"): ProgramScenariosPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseScenarioPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramScenariosRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramScenariosRelocation(value: unknown, at = "$"): ProgramScenariosRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramScenariosRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramScenariosRemoval(value: unknown, at = "$"): ProgramScenariosRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramSearchFiltersDelta(value: unknown, at = "$"): ProgramSearchFiltersDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramSearchFiltersRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramSearchFiltersInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramSearchFiltersRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramSearchFiltersPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramSearchFiltersInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").SearchFilter;
}

export function parseProgramSearchFiltersInsertion(value: unknown, at = "$"): ProgramSearchFiltersInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseSearchFilter(row["row"], `${at}.row`),
  };
}

export interface ProgramSearchFiltersPatchEntry {
  readonly id: string;
  readonly patch: SearchFilterPatch;
}

export function parseProgramSearchFiltersPatchEntry(value: unknown, at = "$"): ProgramSearchFiltersPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseSearchFilterPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramSearchFiltersRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramSearchFiltersRelocation(value: unknown, at = "$"): ProgramSearchFiltersRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramSearchFiltersRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramSearchFiltersRemoval(value: unknown, at = "$"): ProgramSearchFiltersRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramStatusRecordsDelta(value: unknown, at = "$"): ProgramStatusRecordsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramStatusRecordsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramStatusRecordsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramStatusRecordsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramStatusRecordsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramStatusRecordsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").StatusRecord;
}

export function parseProgramStatusRecordsInsertion(value: unknown, at = "$"): ProgramStatusRecordsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseStatusRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramStatusRecordsPatchEntry {
  readonly id: string;
  readonly patch: StatusRecordPatch;
}

export function parseProgramStatusRecordsPatchEntry(value: unknown, at = "$"): ProgramStatusRecordsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseStatusRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramStatusRecordsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramStatusRecordsRelocation(value: unknown, at = "$"): ProgramStatusRecordsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramStatusRecordsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramStatusRecordsRemoval(value: unknown, at = "$"): ProgramStatusRecordsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramSurveysDelta(value: unknown, at = "$"): ProgramSurveysDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramSurveysRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramSurveysInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramSurveysRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramSurveysPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramSurveysInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Survey;
}

export function parseProgramSurveysInsertion(value: unknown, at = "$"): ProgramSurveysInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseSurvey(row["row"], `${at}.row`),
  };
}

export interface ProgramSurveysPatchEntry {
  readonly id: string;
  readonly patch: SurveyPatch;
}

export function parseProgramSurveysPatchEntry(value: unknown, at = "$"): ProgramSurveysPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseSurveyPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramSurveysRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramSurveysRelocation(value: unknown, at = "$"): ProgramSurveysRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramSurveysRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramSurveysRemoval(value: unknown, at = "$"): ProgramSurveysRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramTemplatesDelta(value: unknown, at = "$"): ProgramTemplatesDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramTemplatesRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramTemplatesInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramTemplatesRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramTemplatesPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramTemplatesInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").TemplateRecord;
}

export function parseProgramTemplatesInsertion(value: unknown, at = "$"): ProgramTemplatesInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseTemplateRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramTemplatesPatchEntry {
  readonly id: string;
  readonly patch: TemplateRecordPatch;
}

export function parseProgramTemplatesPatchEntry(value: unknown, at = "$"): ProgramTemplatesPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseTemplateRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramTemplatesRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramTemplatesRelocation(value: unknown, at = "$"): ProgramTemplatesRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramTemplatesRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramTemplatesRemoval(value: unknown, at = "$"): ProgramTemplatesRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramTracesDelta(value: unknown, at = "$"): ProgramTracesDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramTracesRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramTracesInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramTracesRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramTracesPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramTracesInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").TraceLink;
}

export function parseProgramTracesInsertion(value: unknown, at = "$"): ProgramTracesInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseTraceLink(row["row"], `${at}.row`),
  };
}

export interface ProgramTracesPatchEntry {
  readonly id: string;
  readonly patch: TraceLinkPatch;
}

export function parseProgramTracesPatchEntry(value: unknown, at = "$"): ProgramTracesPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseTraceLinkPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramTracesRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramTracesRelocation(value: unknown, at = "$"): ProgramTracesRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramTracesRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramTracesRemoval(value: unknown, at = "$"): ProgramTracesRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramValidationsDelta(value: unknown, at = "$"): ProgramValidationsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramValidationsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramValidationsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramValidationsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramValidationsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramValidationsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").ValidationRecord;
}

export function parseProgramValidationsInsertion(value: unknown, at = "$"): ProgramValidationsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseValidationRecord(row["row"], `${at}.row`),
  };
}

export interface ProgramValidationsPatchEntry {
  readonly id: string;
  readonly patch: ValidationRecordPatch;
}

export function parseProgramValidationsPatchEntry(value: unknown, at = "$"): ProgramValidationsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseValidationRecordPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramValidationsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramValidationsRelocation(value: unknown, at = "$"): ProgramValidationsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramValidationsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramValidationsRemoval(value: unknown, at = "$"): ProgramValidationsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramWorkshopsDelta(value: unknown, at = "$"): ProgramWorkshopsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramWorkshopsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramWorkshopsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramWorkshopsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramWorkshopsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramWorkshopsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Workshop;
}

export function parseProgramWorkshopsInsertion(value: unknown, at = "$"): ProgramWorkshopsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseWorkshop(row["row"], `${at}.row`),
  };
}

export interface ProgramWorkshopsPatchEntry {
  readonly id: string;
  readonly patch: WorkshopPatch;
}

export function parseProgramWorkshopsPatchEntry(value: unknown, at = "$"): ProgramWorkshopsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseWorkshopPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramWorkshopsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramWorkshopsRelocation(value: unknown, at = "$"): ProgramWorkshopsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramWorkshopsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramWorkshopsRemoval(value: unknown, at = "$"): ProgramWorkshopsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProjectDefinitionEdit(value: unknown, at = "$"): ProjectDefinitionEdit {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["set", "patch"]);
  return {
    set: (row["set"] === null ? null : parseProjectDefinition(row["set"], `${at}.set`)),
    patch: (row["patch"] === null ? null : parseProjectDefinitionPatch(row["patch"], `${at}.patch`)),
  };
}

export type ProjectDefinitionPatch = Readonly<Record<string, unknown>>;

export function parseProjectDefinitionPatch(value: unknown, at = "$"): ProjectDefinitionPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type QualityRecordPatch = Readonly<Record<string, unknown>>;

export function parseQualityRecordPatch(value: unknown, at = "$"): QualityRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type ReportRecordPatch = Readonly<Record<string, unknown>>;

export function parseReportRecordPatch(value: unknown, at = "$"): ReportRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type RequirementPatch = Readonly<Record<string, unknown>>;

export function parseRequirementPatch(value: unknown, at = "$"): RequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type RiskPatch = Readonly<Record<string, unknown>>;

export function parseRiskPatch(value: unknown, at = "$"): RiskPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type ScenarioPatch = Readonly<Record<string, unknown>>;

export function parseScenarioPatch(value: unknown, at = "$"): ScenarioPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type SearchFilterPatch = Readonly<Record<string, unknown>>;

export function parseSearchFilterPatch(value: unknown, at = "$"): SearchFilterPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type StatusRecordPatch = Readonly<Record<string, unknown>>;

export function parseStatusRecordPatch(value: unknown, at = "$"): StatusRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type SurveyPatch = Readonly<Record<string, unknown>>;

export function parseSurveyPatch(value: unknown, at = "$"): SurveyPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type TemplateRecordPatch = Readonly<Record<string, unknown>>;

export function parseTemplateRecordPatch(value: unknown, at = "$"): TemplateRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type TraceLinkPatch = Readonly<Record<string, unknown>>;

export function parseTraceLinkPatch(value: unknown, at = "$"): TraceLinkPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type ValidationRecordPatch = Readonly<Record<string, unknown>>;

export function parseValidationRecordPatch(value: unknown, at = "$"): ValidationRecordPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type WorkshopPatch = Readonly<Record<string, unknown>>;

export function parseWorkshopPatch(value: unknown, at = "$"): WorkshopPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}
