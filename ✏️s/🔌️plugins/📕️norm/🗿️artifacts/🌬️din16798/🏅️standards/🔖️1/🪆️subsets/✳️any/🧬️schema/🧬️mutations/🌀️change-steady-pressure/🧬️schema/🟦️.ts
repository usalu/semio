/** 📐️ Wire reader for `ChangeSteadyPressure`. */
import { normWireNullable, normWireObject, normWireRequired, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type Din16798SteadyPressureEvidence, parseDin16798SteadyPressureEvidence } from "../../../📸️snapshot/🟦️.ts";
export type ChangeSteadyPressure = { value: Din16798SteadyPressureEvidence | null };
export const parseChangeSteadyPressure: NormWireReader<ChangeSteadyPressure> = normWireObject({ value: normWireRequired(normWireNullable(parseDin16798SteadyPressureEvidence)) });
