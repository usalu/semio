/** 📐️ Wire reader for `ChangeEnvelopePressureTest`. */
import { normWireNullable, normWireObject, normWireRequired, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type EnvelopePressureTestEvidence, parseEnvelopePressureTestEvidence } from "../../../📸️snapshot/🟦️.ts";
export type ChangeEnvelopePressureTest = { value: EnvelopePressureTestEvidence | null };
export const parseChangeEnvelopePressureTest: NormWireReader<ChangeEnvelopePressureTest> = normWireObject({ value: normWireRequired(normWireNullable(parseEnvelopePressureTestEvidence)) });
