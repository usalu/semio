import {isDeepStrictEqual} from "node:util";

type CentralAirSnapshot = {model?: Record<string, unknown>};
const collections = ["air_system_designs", "air_loops", "outdoor_air_systems", "setpoint_managers", "zones"] as const;

/** 🗃️ Checks that the native export kept the authored air design and the objects that drive it. */
export function preservesCentralAir(expected: CentralAirSnapshot, actual: CentralAirSnapshot | null): boolean {
  return !!expected.model?.schedules && isDeepStrictEqual(actual?.model?.schedules, expected.model.schedules) && collections.every(key => {
    const authored = expected.model?.[key];
    return Array.isArray(authored) && authored.length > 0 && isDeepStrictEqual(actual?.model?.[key], authored);
  });
}
