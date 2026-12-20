/** 📐️ Wire reader for `ChangeEnvelopePressureTest`. */
import { normWireNullable, normWireObject, normWireRequired, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type Din16798EnvelopePressureTestEvidence, parseDin16798EnvelopePressureTestEvidence } from "../../../📸️snapshot/🟦️.ts";
export type ChangeEnvelopePressureTest = { value: Din16798EnvelopePressureTestEvidence | null };
export const parseChangeEnvelopePressureTest: NormWireReader<ChangeEnvelopePressureTest> = normWireObject({ value: normWireRequired(normWireNullable(parseDin16798EnvelopePressureTestEvidence)) });
