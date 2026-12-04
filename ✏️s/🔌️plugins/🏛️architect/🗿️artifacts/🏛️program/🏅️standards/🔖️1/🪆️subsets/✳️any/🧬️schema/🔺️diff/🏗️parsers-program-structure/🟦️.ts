/** 🏗️ ProgramSnapshot diff schema: the parsers of the program-structure registers (stakeholders to access rules). */
import { architectProgramDiffGuardArray, architectProgramDiffGuardClosed, architectProgramDiffGuardInteger, architectProgramDiffGuardObject, architectProgramDiffGuardString } from "../🛡️guard/🟦️.ts";
import type { ProgramAccessRulesDelta, ProgramActivitiesDelta, ProgramAdjacenciesDelta, ProgramElementsDelta, ProgramFlowsDelta, ProgramFunctionsDelta, ProgramProcessesDelta, ProgramQuantitiesDelta, ProgramRelationshipsDelta, ProgramStakeholdersDelta, ProgramUsersDelta } from "../🧱️deltas-program-structure/🟦️.ts";
import { parseAccessRule, parseActivity, parseAdjacency, parseFlowRequirement, parseFunction, parseProcess, parseProgramElement, parseQuantityRequirement, parseRelationship, parseStakeholder, parseUserProfile } from "../../🟦️.ts";

export type AccessRulePatch = Readonly<Record<string, unknown>>;

export function parseAccessRulePatch(value: unknown, at = "$"): AccessRulePatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type ActivityPatch = Readonly<Record<string, unknown>>;

export function parseActivityPatch(value: unknown, at = "$"): ActivityPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type AdjacencyPatch = Readonly<Record<string, unknown>>;

export function parseAdjacencyPatch(value: unknown, at = "$"): AdjacencyPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type FlowRequirementPatch = Readonly<Record<string, unknown>>;

export function parseFlowRequirementPatch(value: unknown, at = "$"): FlowRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type FunctionPatch = Readonly<Record<string, unknown>>;

export function parseFunctionPatch(value: unknown, at = "$"): FunctionPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type ProcessPatch = Readonly<Record<string, unknown>>;

export function parseProcessPatch(value: unknown, at = "$"): ProcessPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export function parseProgramAccessRulesDelta(value: unknown, at = "$"): ProgramAccessRulesDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramAccessRulesRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramAccessRulesInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramAccessRulesRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramAccessRulesPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramAccessRulesInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").AccessRule;
}

export function parseProgramAccessRulesInsertion(value: unknown, at = "$"): ProgramAccessRulesInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseAccessRule(row["row"], `${at}.row`),
  };
}

export interface ProgramAccessRulesPatchEntry {
  readonly id: string;
  readonly patch: AccessRulePatch;
}

export function parseProgramAccessRulesPatchEntry(value: unknown, at = "$"): ProgramAccessRulesPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseAccessRulePatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramAccessRulesRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramAccessRulesRelocation(value: unknown, at = "$"): ProgramAccessRulesRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramAccessRulesRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramAccessRulesRemoval(value: unknown, at = "$"): ProgramAccessRulesRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramActivitiesDelta(value: unknown, at = "$"): ProgramActivitiesDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramActivitiesRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramActivitiesInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramActivitiesRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramActivitiesPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramActivitiesInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Activity;
}

export function parseProgramActivitiesInsertion(value: unknown, at = "$"): ProgramActivitiesInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseActivity(row["row"], `${at}.row`),
  };
}

export interface ProgramActivitiesPatchEntry {
  readonly id: string;
  readonly patch: ActivityPatch;
}

export function parseProgramActivitiesPatchEntry(value: unknown, at = "$"): ProgramActivitiesPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseActivityPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramActivitiesRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramActivitiesRelocation(value: unknown, at = "$"): ProgramActivitiesRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramActivitiesRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramActivitiesRemoval(value: unknown, at = "$"): ProgramActivitiesRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramAdjacenciesDelta(value: unknown, at = "$"): ProgramAdjacenciesDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramAdjacenciesRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramAdjacenciesInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramAdjacenciesRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramAdjacenciesPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramAdjacenciesInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Adjacency;
}

export function parseProgramAdjacenciesInsertion(value: unknown, at = "$"): ProgramAdjacenciesInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseAdjacency(row["row"], `${at}.row`),
  };
}

export interface ProgramAdjacenciesPatchEntry {
  readonly id: string;
  readonly patch: AdjacencyPatch;
}

export function parseProgramAdjacenciesPatchEntry(value: unknown, at = "$"): ProgramAdjacenciesPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseAdjacencyPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramAdjacenciesRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramAdjacenciesRelocation(value: unknown, at = "$"): ProgramAdjacenciesRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramAdjacenciesRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramAdjacenciesRemoval(value: unknown, at = "$"): ProgramAdjacenciesRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export type ProgramElementPatch = Readonly<Record<string, unknown>>;

export function parseProgramElementPatch(value: unknown, at = "$"): ProgramElementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export function parseProgramElementsDelta(value: unknown, at = "$"): ProgramElementsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramElementsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramElementsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramElementsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramElementsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramElementsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").ProgramElement;
}

export function parseProgramElementsInsertion(value: unknown, at = "$"): ProgramElementsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseProgramElement(row["row"], `${at}.row`),
  };
}

export interface ProgramElementsPatchEntry {
  readonly id: string;
  readonly patch: ProgramElementPatch;
}

export function parseProgramElementsPatchEntry(value: unknown, at = "$"): ProgramElementsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseProgramElementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramElementsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramElementsRelocation(value: unknown, at = "$"): ProgramElementsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramElementsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramElementsRemoval(value: unknown, at = "$"): ProgramElementsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramFlowsDelta(value: unknown, at = "$"): ProgramFlowsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramFlowsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramFlowsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramFlowsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramFlowsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramFlowsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").FlowRequirement;
}

export function parseProgramFlowsInsertion(value: unknown, at = "$"): ProgramFlowsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseFlowRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramFlowsPatchEntry {
  readonly id: string;
  readonly patch: FlowRequirementPatch;
}

export function parseProgramFlowsPatchEntry(value: unknown, at = "$"): ProgramFlowsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseFlowRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramFlowsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramFlowsRelocation(value: unknown, at = "$"): ProgramFlowsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramFlowsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramFlowsRemoval(value: unknown, at = "$"): ProgramFlowsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramFunctionsDelta(value: unknown, at = "$"): ProgramFunctionsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramFunctionsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramFunctionsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramFunctionsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramFunctionsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramFunctionsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Function;
}

export function parseProgramFunctionsInsertion(value: unknown, at = "$"): ProgramFunctionsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseFunction(row["row"], `${at}.row`),
  };
}

export interface ProgramFunctionsPatchEntry {
  readonly id: string;
  readonly patch: FunctionPatch;
}

export function parseProgramFunctionsPatchEntry(value: unknown, at = "$"): ProgramFunctionsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseFunctionPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramFunctionsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramFunctionsRelocation(value: unknown, at = "$"): ProgramFunctionsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramFunctionsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramFunctionsRemoval(value: unknown, at = "$"): ProgramFunctionsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramProcessesDelta(value: unknown, at = "$"): ProgramProcessesDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramProcessesRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramProcessesInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramProcessesRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramProcessesPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramProcessesInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Process;
}

export function parseProgramProcessesInsertion(value: unknown, at = "$"): ProgramProcessesInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseProcess(row["row"], `${at}.row`),
  };
}

export interface ProgramProcessesPatchEntry {
  readonly id: string;
  readonly patch: ProcessPatch;
}

export function parseProgramProcessesPatchEntry(value: unknown, at = "$"): ProgramProcessesPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseProcessPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramProcessesRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramProcessesRelocation(value: unknown, at = "$"): ProgramProcessesRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramProcessesRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramProcessesRemoval(value: unknown, at = "$"): ProgramProcessesRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramQuantitiesDelta(value: unknown, at = "$"): ProgramQuantitiesDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramQuantitiesRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramQuantitiesInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramQuantitiesRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramQuantitiesPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramQuantitiesInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").QuantityRequirement;
}

export function parseProgramQuantitiesInsertion(value: unknown, at = "$"): ProgramQuantitiesInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseQuantityRequirement(row["row"], `${at}.row`),
  };
}

export interface ProgramQuantitiesPatchEntry {
  readonly id: string;
  readonly patch: QuantityRequirementPatch;
}

export function parseProgramQuantitiesPatchEntry(value: unknown, at = "$"): ProgramQuantitiesPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseQuantityRequirementPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramQuantitiesRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramQuantitiesRelocation(value: unknown, at = "$"): ProgramQuantitiesRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramQuantitiesRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramQuantitiesRemoval(value: unknown, at = "$"): ProgramQuantitiesRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramRelationshipsDelta(value: unknown, at = "$"): ProgramRelationshipsDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramRelationshipsRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramRelationshipsInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramRelationshipsRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramRelationshipsPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramRelationshipsInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Relationship;
}

export function parseProgramRelationshipsInsertion(value: unknown, at = "$"): ProgramRelationshipsInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseRelationship(row["row"], `${at}.row`),
  };
}

export interface ProgramRelationshipsPatchEntry {
  readonly id: string;
  readonly patch: RelationshipPatch;
}

export function parseProgramRelationshipsPatchEntry(value: unknown, at = "$"): ProgramRelationshipsPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseRelationshipPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramRelationshipsRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramRelationshipsRelocation(value: unknown, at = "$"): ProgramRelationshipsRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramRelationshipsRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramRelationshipsRemoval(value: unknown, at = "$"): ProgramRelationshipsRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramStakeholdersDelta(value: unknown, at = "$"): ProgramStakeholdersDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramStakeholdersRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramStakeholdersInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramStakeholdersRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramStakeholdersPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramStakeholdersInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").Stakeholder;
}

export function parseProgramStakeholdersInsertion(value: unknown, at = "$"): ProgramStakeholdersInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseStakeholder(row["row"], `${at}.row`),
  };
}

export interface ProgramStakeholdersPatchEntry {
  readonly id: string;
  readonly patch: StakeholderPatch;
}

export function parseProgramStakeholdersPatchEntry(value: unknown, at = "$"): ProgramStakeholdersPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseStakeholderPatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramStakeholdersRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramStakeholdersRelocation(value: unknown, at = "$"): ProgramStakeholdersRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramStakeholdersRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramStakeholdersRemoval(value: unknown, at = "$"): ProgramStakeholdersRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export function parseProgramUsersDelta(value: unknown, at = "$"): ProgramUsersDelta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: architectProgramDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseProgramUsersRemoval(item, `${at}.removed[${index}]`)),
    inserted: architectProgramDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseProgramUsersInsertion(item, `${at}.inserted[${index}]`)),
    moved: architectProgramDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseProgramUsersRelocation(item, `${at}.moved[${index}]`)),
    modified: architectProgramDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseProgramUsersPatchEntry(item, `${at}.modified[${index}]`)),
  };
}

export interface ProgramUsersInsertion {
  readonly index: number;
  readonly row: import("../🟦️.ts").UserProfile;
}

export function parseProgramUsersInsertion(value: unknown, at = "$"): ProgramUsersInsertion {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["index", "row"]);
  return {
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    row: parseUserProfile(row["row"], `${at}.row`),
  };
}

export interface ProgramUsersPatchEntry {
  readonly id: string;
  readonly patch: UserProfilePatch;
}

export function parseProgramUsersPatchEntry(value: unknown, at = "$"): ProgramUsersPatchEntry {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    patch: parseUserProfilePatch(row["patch"], `${at}.patch`),
  };
}

export interface ProgramUsersRelocation {
  readonly id: string;
  readonly from: number;
  readonly to: number;
}

export function parseProgramUsersRelocation(value: unknown, at = "$"): ProgramUsersRelocation {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    from: architectProgramDiffGuardInteger(row["from"], `${at}.from`, {"minimum": 0}),
    to: architectProgramDiffGuardInteger(row["to"], `${at}.to`, {"minimum": 0}),
  };
}

export interface ProgramUsersRemoval {
  readonly id: string;
  readonly index: number;
}

export function parseProgramUsersRemoval(value: unknown, at = "$"): ProgramUsersRemoval {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["id", "index"]);
  return {
    id: architectProgramDiffGuardString(row["id"], `${at}.id`),
    index: architectProgramDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
  };
}

export type QuantityRequirementPatch = Readonly<Record<string, unknown>>;

export function parseQuantityRequirementPatch(value: unknown, at = "$"): QuantityRequirementPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type RelationshipPatch = Readonly<Record<string, unknown>>;

export function parseRelationshipPatch(value: unknown, at = "$"): RelationshipPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type StakeholderPatch = Readonly<Record<string, unknown>>;

export function parseStakeholderPatch(value: unknown, at = "$"): StakeholderPatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}

export type UserProfilePatch = Readonly<Record<string, unknown>>;

export function parseUserProfilePatch(value: unknown, at = "$"): UserProfilePatch {
  return architectProgramDiffGuardObject(value, `${at}`);
}
