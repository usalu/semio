import type { EnergyModelCameraPose, EnergyModelViewState, EnergyModelWindowConfig } from "../🟦️";

export type EnergyModelWindowConfigMutation = { kind: "set-camera"; camera?: EnergyModelCameraPose } | { kind: "set-hidden-zones"; hiddenZones: number[] } | { kind: "show-view"; plan: boolean; preset: EnergyModelCameraPose } | { kind: "restore-view"; camera?: EnergyModelCameraPose; view: EnergyModelViewState };

export function applyEnergyModelWindowConfigMutation(_state: EnergyModelWindowConfig, mutation: EnergyModelWindowConfigMutation): EnergyModelWindowConfig {
  if (mutation.kind === "set-camera") return { ..._state, camera: mutation.camera };
  if (mutation.kind === "set-hidden-zones") return { ..._state, hiddenZones: mutation.hiddenZones };
  if (mutation.kind === "restore-view") return { ..._state, camera: mutation.camera, view: mutation.view };
  return { ..._state, view: { ..._state.view, plan: mutation.plan } };
}
