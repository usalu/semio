/** 📐️ Wire reader for `ChangeSteadyPressure`. */
import { normWireNullable, normWireObject, normWireRequired, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type SteadyPressureEvidence, parseSteadyPressureEvidence } from "../../../📸️snapshot/🟦️.ts";
export type ChangeSteadyPressure = { value: SteadyPressureEvidence | null };
export const parseChangeSteadyPressure: NormWireReader<ChangeSteadyPressure> = normWireObject({ value: normWireRequired(normWireNullable(parseSteadyPressureEvidence)) });
