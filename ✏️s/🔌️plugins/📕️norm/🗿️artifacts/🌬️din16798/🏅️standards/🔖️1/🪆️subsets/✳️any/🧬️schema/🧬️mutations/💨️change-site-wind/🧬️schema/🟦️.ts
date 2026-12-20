/** 📐️ Wire reader for `ChangeSiteWind`. */
import { normWireNullable, normWireObject, normWireRequired, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type Din16798SiteWindEvidence, parseDin16798SiteWindEvidence } from "../../../📸️snapshot/🟦️.ts";
export type ChangeSiteWind = { value: Din16798SiteWindEvidence | null };
export const parseChangeSiteWind: NormWireReader<ChangeSiteWind> = normWireObject({ value: normWireRequired(normWireNullable(parseDin16798SiteWindEvidence)) });
