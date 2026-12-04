/** 🧬️ ProgramSnapshot diff schema — sparse field delta. */

import { architectProgramArtifactGuardExactObject, PROGRAM_ARTIFACT_FIELDS } from "../🟦️.ts";
import type { ProgramDiff } from "./🧾️program-diff/🟦️.ts";
export type { ProgramDiff } from "./🧾️program-diff/🟦️.ts";

export type { ProgramAccessibilityDelta, ProgramCommunicationDelta, ProgramCostsDelta, ProgramDeliveryDelta, ProgramEnvironmentalDelta, ProgramEquipmentDelta, ProgramFlexibilityDelta, ProgramGrowthDelta, ProgramHumanFactorsDelta, ProgramInformationDelta, ProgramInfrastructureDelta, ProgramOperationsDelta, ProgramOrganizationalDelta, ProgramPrivacyDelta, ProgramRegulatoryDelta, ProgramResilienceDelta, ProgramResourcesDelta, ProgramSafetyDelta, ProgramSchedulesDelta, ProgramSecurityDelta, ProgramServicesDelta, ProgramSiteContextDelta, ProgramStorageDelta, ProgramSustainabilityDelta, ProgramWayfindingDelta } from "./📋️deltas-requirements/🟦️.ts";
export type { GovernanceEdit, ProgramAnalysesDelta, ProgramApprovalsDelta, ProgramArtifactsDelta, ProgramAssumptionsDelta, ProgramAuditEventsDelta, ProgramBenchmarksDelta, ProgramChangesDelta, ProgramCollaborationDelta, ProgramComplianceRecordsDelta, ProgramConflictsDelta, ProgramConstraintsDelta, ProgramDecisionsDelta, ProgramIssuesDelta, ProgramKnowledgeDelta, ProgramMeetingsDelta, ProgramMetaEdit, ProgramOptionsDelta, ProgramPerformanceDelta, ProgramPrioritiesDelta, ProgramQualityDelta, ProgramReportsDelta, ProgramRequirementsDelta, ProgramRisksDelta, ProgramScenariosDelta, ProgramSearchFiltersDelta, ProgramStatusRecordsDelta, ProgramSurveysDelta, ProgramTemplatesDelta, ProgramTracesDelta, ProgramValidationsDelta, ProgramWorkshopsDelta, ProjectDefinitionEdit } from "./🗃️deltas-records/🟦️.ts";
export type { ProgramAccessRulesDelta, ProgramActivitiesDelta, ProgramAdjacenciesDelta, ProgramElementsDelta, ProgramFlowsDelta, ProgramFunctionsDelta, ProgramProcessesDelta, ProgramQuantitiesDelta, ProgramRelationshipsDelta, ProgramStakeholdersDelta, ProgramUsersDelta } from "./🧱️deltas-program-structure/🟦️.ts";

export type { ProgramBenchmarksInsertion, ProgramKnowledgeInsertion } from "./🗃️deltas-records/🟦️.ts";

export { parseBenchmarkRecord, parseKnowledgeRecord } from "../🟦️.ts";
export type { BenchmarkRecord, KnowledgeRecord } from "../🟦️.ts";

export * from "./🛡️guard/🟦️.ts";
export * from "./🧩️parsers-shared/🟦️.ts";
export * from "./🏗️parsers-program-structure/🟦️.ts";
export * from "./📐️parsers-requirements/🟦️.ts";
export * from "./🗂️parsers-records/🟦️.ts";

export const PROGRAM_DIFF_FIELDS = PROGRAM_ARTIFACT_FIELDS.filter((field) => field !== "knowledgePayload" && field !== "benchmarksPayload");

export function parseProgramDiff(value: unknown, at = "$"): ProgramDiff {
  const row = architectProgramArtifactGuardExactObject(value, at, PROGRAM_DIFF_FIELDS);
  return row as unknown as ProgramDiff;
}
