/** 🧬️ config schema of `s.nest.nest3d`. */
export interface Nest3dConfig {
  orbitTargetX: number;
  orbitTargetY: number;
  orbitTargetZ: number;
  orbitYaw: number;
  orbitPitch: number;
  orbitDistance: number;
  pinOnDrop: boolean;
  snapping: boolean;
  showLabels: boolean;
  activeTool: string;
  sectionAxis: string;
  sectionFraction: number;
  loadStep: number;
}
