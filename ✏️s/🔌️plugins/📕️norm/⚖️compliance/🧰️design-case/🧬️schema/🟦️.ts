/** 🗂️ `InputVocabulary` wire twin: the typed input vocabulary of an artifact's catalogue, plus the neutral design-case rows artifacts embed, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireAny, normWireArray, normWireBoolean, normWireInteger, normWireLength, normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireOptional, normWirePattern, normWireRange, normWireRef, normWireRequired, normWireString, type NormWireReader } from "../../../📇️registry/🧬️contract/🟦️.ts";

export interface InputVocabulary {
  "$schema"?: string;
  artifact: string;
  inputs: InputSpec[];
}

export type InputKind = "number" | "vector" | "series" | "choice" | "text";

export interface InputChoice {
  value: string;
  en: string;
  de: string;
}

export interface InputSpec {
  key: string;
  scope: string;
  kind: InputKind;
  en: string;
  de: string;
  unit?: string;
  unitId?: string;
  min?: number;
  max?: number;
  confidence?: "high" | "medium" | "low";
  note?: string;
  lever?: boolean;
  whole?: boolean;
  yesNo?: boolean;
  example?: number | string;
  choices?: InputChoice[];
}

export interface CaseEntryGeometry {
  width: string;
  height: string;
}

export interface CaseEntry {
  id: string;
  part: string;
  clause: string;
  en: string;
  de: string;
  inputs: string[];
  geometry?: CaseEntryGeometry;
}

export interface CaseNumber {
  id: string;
  value: number;
}

export interface CaseText {
  id: string;
  value: string;
}

export interface CaseRow {
  id: string;
  labelEn: string;
  labelDe: string;
  entryId: string;
  numbers: CaseNumber[];
  texts: CaseText[];
}

export interface CaseNumberPatch {
  value?: number | null;
}

export interface CaseNumberRemoval {
  id: string;
  index: number;
}

export interface CaseNumberInsertion {
  index: number;
  row: CaseNumber;
}

export interface CaseNumberRelocation {
  id: string;
  from: number;
  to: number;
}

export interface CaseNumberModification {
  id: string;
  patch: CaseNumberPatch;
}

export interface CaseNumberDelta {
  removed: CaseNumberRemoval[];
  inserted: CaseNumberInsertion[];
  moved: CaseNumberRelocation[];
  modified: CaseNumberModification[];
}

export interface CaseTextPatch {
  value?: string | null;
}

export interface CaseTextRemoval {
  id: string;
  index: number;
}

export interface CaseTextInsertion {
  index: number;
  row: CaseText;
}

export interface CaseTextRelocation {
  id: string;
  from: number;
  to: number;
}

export interface CaseTextModification {
  id: string;
  patch: CaseTextPatch;
}

export interface CaseTextDelta {
  removed: CaseTextRemoval[];
  inserted: CaseTextInsertion[];
  moved: CaseTextRelocation[];
  modified: CaseTextModification[];
}

export interface CaseRowPatch {
  labelEn?: string | null;
  labelDe?: string | null;
  entryId?: string | null;
  numbers?: CaseNumberDelta;
  texts?: CaseTextDelta;
}

export interface CaseRowRemoval {
  id: string;
  index: number;
}

export interface CaseRowInsertion {
  index: number;
  row: CaseRow;
}

export interface CaseRowRelocation {
  id: string;
  from: number;
  to: number;
}

export interface CaseRowModification {
  id: string;
  patch: CaseRowPatch;
}

export interface CaseRowDelta {
  removed: CaseRowRemoval[];
  inserted: CaseRowInsertion[];
  moved: CaseRowRelocation[];
  modified: CaseRowModification[];
}

export const parseInputVocabulary: NormWireReader<InputVocabulary> = normWireObject<InputVocabulary>({ "$schema": normWireOptional(normWireString), artifact: normWireRequired(normWireString), inputs: normWireRequired(normWireArray(normWireRef(() => parseInputSpec))) });
export const parseInputKind: NormWireReader<InputKind> = normWireLiteral("number", "vector", "series", "choice", "text");
export const parseInputChoice: NormWireReader<InputChoice> = normWireObject<InputChoice>({ value: normWireRequired(normWireLength(normWireString, {"minLength":1})), en: normWireRequired(normWireLength(normWireString, {"minLength":1})), de: normWireRequired(normWireLength(normWireString, {"minLength":1})) });
export const parseInputSpec: NormWireReader<InputSpec> = normWireObject<InputSpec>({ key: normWireRequired(normWirePattern(normWireString, "^[a-z][a-z0-9_]*$")), scope: normWireRequired(normWireString), kind: normWireRequired(normWireRef(() => parseInputKind)), en: normWireRequired(normWireLength(normWireString, {"minLength":1})), de: normWireRequired(normWireLength(normWireString, {"minLength":1})), unit: normWireOptional(normWireString), unitId: normWireOptional(normWireString), min: normWireOptional(normWireNumber), max: normWireOptional(normWireNumber), confidence: normWireOptional(normWireLiteral("high", "medium", "low")), note: normWireOptional(normWireString), lever: normWireOptional(normWireBoolean), whole: normWireOptional(normWireBoolean), yesNo: normWireOptional(normWireBoolean), example: normWireOptional(normWireAny<[number, string]>(normWireNumber, normWireString)), choices: normWireOptional(normWireArray(normWireRef(() => parseInputChoice))) });
export const parseCaseEntryGeometry: NormWireReader<CaseEntryGeometry> = normWireObject<CaseEntryGeometry>({ width: normWireRequired(normWireString), height: normWireRequired(normWireString) });
export const parseCaseEntry: NormWireReader<CaseEntry> = normWireObject<CaseEntry>({ id: normWireRequired(normWireLength(normWireString, {"minLength":1})), part: normWireRequired(normWireString), clause: normWireRequired(normWireString), en: normWireRequired(normWireLength(normWireString, {"minLength":1})), de: normWireRequired(normWireLength(normWireString, {"minLength":1})), inputs: normWireRequired(normWireArray(normWireString)), geometry: normWireOptional(normWireRef(() => parseCaseEntryGeometry)) });
export const parseCaseNumber: NormWireReader<CaseNumber> = normWireObject<CaseNumber>({ id: normWireRequired(normWireString), value: normWireRequired(normWireNumber) });
export const parseCaseText: NormWireReader<CaseText> = normWireObject<CaseText>({ id: normWireRequired(normWireString), value: normWireRequired(normWireString) });
export const parseCaseRow: NormWireReader<CaseRow> = normWireObject<CaseRow>({ id: normWireRequired(normWireLength(normWireString, {"minLength":1})), labelEn: normWireRequired(normWireString), labelDe: normWireRequired(normWireString), entryId: normWireRequired(normWireLength(normWireString, {"minLength":1})), numbers: normWireRequired(normWireArray(normWireRef(() => parseCaseNumber))), texts: normWireRequired(normWireArray(normWireRef(() => parseCaseText))) });
export const parseCaseNumberPatch: NormWireReader<CaseNumberPatch> = normWireObject<CaseNumberPatch>({ value: normWireOptional(normWireNullable(normWireNumber)) });
export const parseCaseNumberRemoval: NormWireReader<CaseNumberRemoval> = normWireObject<CaseNumberRemoval>({ id: normWireRequired(normWireString), index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})) });
export const parseCaseNumberInsertion: NormWireReader<CaseNumberInsertion> = normWireObject<CaseNumberInsertion>({ index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})), row: normWireRequired(normWireRef(() => parseCaseNumber)) });
export const parseCaseNumberRelocation: NormWireReader<CaseNumberRelocation> = normWireObject<CaseNumberRelocation>({ id: normWireRequired(normWireString), from: normWireRequired(normWireRange(normWireInteger, {"minimum":0})), to: normWireRequired(normWireRange(normWireInteger, {"minimum":0})) });
export const parseCaseNumberModification: NormWireReader<CaseNumberModification> = normWireObject<CaseNumberModification>({ id: normWireRequired(normWireString), patch: normWireRequired(normWireRef(() => parseCaseNumberPatch)) });
export const parseCaseNumberDelta: NormWireReader<CaseNumberDelta> = normWireObject<CaseNumberDelta>({ removed: normWireRequired(normWireArray(normWireRef(() => parseCaseNumberRemoval))), inserted: normWireRequired(normWireArray(normWireRef(() => parseCaseNumberInsertion))), moved: normWireRequired(normWireArray(normWireRef(() => parseCaseNumberRelocation))), modified: normWireRequired(normWireArray(normWireRef(() => parseCaseNumberModification))) });
export const parseCaseTextPatch: NormWireReader<CaseTextPatch> = normWireObject<CaseTextPatch>({ value: normWireOptional(normWireNullable(normWireString)) });
export const parseCaseTextRemoval: NormWireReader<CaseTextRemoval> = normWireObject<CaseTextRemoval>({ id: normWireRequired(normWireString), index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})) });
export const parseCaseTextInsertion: NormWireReader<CaseTextInsertion> = normWireObject<CaseTextInsertion>({ index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})), row: normWireRequired(normWireRef(() => parseCaseText)) });
export const parseCaseTextRelocation: NormWireReader<CaseTextRelocation> = normWireObject<CaseTextRelocation>({ id: normWireRequired(normWireString), from: normWireRequired(normWireRange(normWireInteger, {"minimum":0})), to: normWireRequired(normWireRange(normWireInteger, {"minimum":0})) });
export const parseCaseTextModification: NormWireReader<CaseTextModification> = normWireObject<CaseTextModification>({ id: normWireRequired(normWireString), patch: normWireRequired(normWireRef(() => parseCaseTextPatch)) });
export const parseCaseTextDelta: NormWireReader<CaseTextDelta> = normWireObject<CaseTextDelta>({ removed: normWireRequired(normWireArray(normWireRef(() => parseCaseTextRemoval))), inserted: normWireRequired(normWireArray(normWireRef(() => parseCaseTextInsertion))), moved: normWireRequired(normWireArray(normWireRef(() => parseCaseTextRelocation))), modified: normWireRequired(normWireArray(normWireRef(() => parseCaseTextModification))) });
export const parseCaseRowPatch: NormWireReader<CaseRowPatch> = normWireObject<CaseRowPatch>({ labelEn: normWireOptional(normWireNullable(normWireString)), labelDe: normWireOptional(normWireNullable(normWireString)), entryId: normWireOptional(normWireNullable(normWireLength(normWireString, {"minLength":1}))), numbers: normWireOptional(normWireRef(() => parseCaseNumberDelta)), texts: normWireOptional(normWireRef(() => parseCaseTextDelta)) });
export const parseCaseRowRemoval: NormWireReader<CaseRowRemoval> = normWireObject<CaseRowRemoval>({ id: normWireRequired(normWireString), index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})) });
export const parseCaseRowInsertion: NormWireReader<CaseRowInsertion> = normWireObject<CaseRowInsertion>({ index: normWireRequired(normWireRange(normWireInteger, {"minimum":0})), row: normWireRequired(normWireRef(() => parseCaseRow)) });
export const parseCaseRowRelocation: NormWireReader<CaseRowRelocation> = normWireObject<CaseRowRelocation>({ id: normWireRequired(normWireString), from: normWireRequired(normWireRange(normWireInteger, {"minimum":0})), to: normWireRequired(normWireRange(normWireInteger, {"minimum":0})) });
export const parseCaseRowModification: NormWireReader<CaseRowModification> = normWireObject<CaseRowModification>({ id: normWireRequired(normWireString), patch: normWireRequired(normWireRef(() => parseCaseRowPatch)) });
export const parseCaseRowDelta: NormWireReader<CaseRowDelta> = normWireObject<CaseRowDelta>({ removed: normWireRequired(normWireArray(normWireRef(() => parseCaseRowRemoval))), inserted: normWireRequired(normWireArray(normWireRef(() => parseCaseRowInsertion))), moved: normWireRequired(normWireArray(normWireRef(() => parseCaseRowRelocation))), modified: normWireRequired(normWireArray(normWireRef(() => parseCaseRowModification))) });
