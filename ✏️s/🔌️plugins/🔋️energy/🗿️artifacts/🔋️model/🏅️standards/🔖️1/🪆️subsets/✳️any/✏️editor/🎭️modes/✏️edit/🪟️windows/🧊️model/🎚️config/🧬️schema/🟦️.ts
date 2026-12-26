export interface EnergyModelCameraPose { position: [number, number, number]; target: [number, number, number]; zoom: number }
export interface EnergyModelViewState { plan?: boolean; framed?: boolean; revision?: number; published?: EnergyModelCameraPose; saved?: EnergyModelCameraPose }
export interface EnergyModelWindowConfig { camera?: EnergyModelCameraPose; hiddenZones?: number[]; view?: EnergyModelViewState }

function triple(value: unknown, field: string): [number, number, number] {
  if (!Array.isArray(value) || value.length !== 3 || value.some((entry) => typeof entry !== "number" || !Number.isFinite(entry))) throw new TypeError(`camera.${field} must be three finite numbers`);
  return value as [number, number, number];
}

export function parseEnergyModelWindowConfig(value: unknown): EnergyModelWindowConfig {
  if (typeof value !== "object" || value === null || Array.isArray(value)) throw new TypeError("EnergyModelWindowConfig must be an object");
  const { camera, hiddenZones } = value as Record<string, unknown>;
  if (hiddenZones !== undefined && (!Array.isArray(hiddenZones) || hiddenZones.length > 512 || new Set(hiddenZones).size !== hiddenZones.length || hiddenZones.some((id) => !Number.isInteger(id) || (id as number) < 0))) throw new TypeError("hiddenZones must be at most 512 distinct zone ids");
  if (camera === undefined) return value as EnergyModelWindowConfig;
  if (typeof camera !== "object" || camera === null || Array.isArray(camera)) throw new TypeError("EnergyModelWindowConfig.camera must be an object");
  const row = camera as Record<string, unknown>;
  triple(row.position, "position");
  triple(row.target, "target");
  if (typeof row.zoom !== "number" || !Number.isFinite(row.zoom) || row.zoom <= 0) throw new TypeError("camera.zoom must be a positive finite number");
  return value as EnergyModelWindowConfig;
}
