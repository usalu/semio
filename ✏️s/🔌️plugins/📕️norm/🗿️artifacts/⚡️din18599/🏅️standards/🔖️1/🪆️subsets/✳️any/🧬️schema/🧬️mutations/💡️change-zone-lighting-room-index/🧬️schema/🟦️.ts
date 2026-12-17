/** ☀️ Explicit lighting room index evidence replacement. */
import { normWireLiteral, normWireNullable, normWireObject, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";
import { parseLightingRoomIndexEvidence, type LightingRoomIndexEvidence } from "../../../📸️snapshot/🟦️.ts";
export interface ChangeZoneLightingRoomIndex { mutation: "changeZoneLightingRoomIndex"; zoneId: string; newLightingRoomIndex: LightingRoomIndexEvidence | null; }
export const parseChangeZoneLightingRoomIndex: NormWireReader<ChangeZoneLightingRoomIndex> = normWireObject<ChangeZoneLightingRoomIndex>({ mutation: normWireRequired(normWireLiteral("changeZoneLightingRoomIndex")), zoneId: normWireRequired(normWireString), newLightingRoomIndex: normWireRequired(normWireNullable(parseLightingRoomIndexEvidence)) });
