/** 🕰️ Explicit occupancy profile selection. */
import { normWireLiteral, normWireNullable, normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";
import { parseOccupancyProfile, type OccupancyProfile } from "../../../📸️snapshot/🟦️.ts";
export interface ChangeZoneOccupancyProfile { mutation: "changeZoneOccupancyProfile"; zoneId: string; newOccupancyProfile: OccupancyProfile | null; }
export const parseChangeZoneOccupancyProfile: NormWireReader<ChangeZoneOccupancyProfile> = normWireObject<ChangeZoneOccupancyProfile>({ mutation: normWireRequired(normWireLiteral("changeZoneOccupancyProfile")), zoneId: normWireRequired(normWireString), newOccupancyProfile: normWireRequired(normWireNullable(parseOccupancyProfile)) });
