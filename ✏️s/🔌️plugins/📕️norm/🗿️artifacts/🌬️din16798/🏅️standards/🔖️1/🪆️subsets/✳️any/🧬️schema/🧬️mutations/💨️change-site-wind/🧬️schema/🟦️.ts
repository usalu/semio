/** 📐️ Wire reader for `ChangeSiteWind`. */
import { normWireNullable, normWireObject, normWireRequired, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type SiteWindEvidence, parseSiteWindEvidence } from "../../../📸️snapshot/🟦️.ts";
export type ChangeSiteWind = { value: SiteWindEvidence | null };
export const parseChangeSiteWind: NormWireReader<ChangeSiteWind> = normWireObject({ value: normWireRequired(normWireNullable(parseSiteWindEvidence)) });
