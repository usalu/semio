/** ☀️ Explicit facade daylight evidence replacement. */
import { normWireLiteral, normWireNullable, normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";
import { parseFacadeDaylightEvidence, type FacadeDaylightEvidence } from "../../../📸️snapshot/🟦️.ts";
export interface ChangeZoneFacadeDaylight { mutation: "changeZoneFacadeDaylight"; zoneId: string; newFacadeDaylight: FacadeDaylightEvidence | null; }
export const parseChangeZoneFacadeDaylight: NormWireReader<ChangeZoneFacadeDaylight> = normWireObject<ChangeZoneFacadeDaylight>({ mutation: normWireRequired(normWireLiteral("changeZoneFacadeDaylight")), zoneId: normWireRequired(normWireString), newFacadeDaylight: normWireRequired(normWireNullable(parseFacadeDaylightEvidence)) });
