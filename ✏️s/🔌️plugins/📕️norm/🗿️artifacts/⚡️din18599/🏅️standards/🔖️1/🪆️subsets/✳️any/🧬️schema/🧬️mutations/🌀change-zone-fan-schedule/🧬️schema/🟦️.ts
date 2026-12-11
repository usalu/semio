/** 🌀 Fan schedule mutation wire payload. */
import { normWireLiteral, normWireNullable, normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";
import { parseFanOperatingSchedule, type FanOperatingSchedule } from "../../../📸️snapshot/🟦️.ts";
export interface ChangeZoneFanSchedule { mutation: "changeZoneFanSchedule"; zoneId: string; newFanSchedule: FanOperatingSchedule | null; }
export const parseChangeZoneFanSchedule: NormWireReader<ChangeZoneFanSchedule> = normWireObject<ChangeZoneFanSchedule>({ mutation: normWireRequired(normWireLiteral("changeZoneFanSchedule")), zoneId: normWireRequired(normWireString), newFanSchedule: normWireRequired(normWireNullable(parseFanOperatingSchedule)) });
