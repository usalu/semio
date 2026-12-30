/** 🧬️ Shooting snapshot schema — artifact-lane fields only. */

import type { ArtifactChild } from "@semio-tech/framework/schema/artifact-reference";

export interface ShootingSnapshot {
  /** 📐️ @state artifact */
  schema: string;
  /** 🎞️ @state artifact */
  assets: ShootingAsset[];
  /** 📤️ @state artifact */
  savedCameras: ShootingSavedCamera[];
  /** 🎬️ @state artifact */
  scene: ShootingSceneLighting;
  /** 🎥️ @state artifact */
  shots: ShootingShot[];
  /** 🟢️ @state artifact */
  activeShotId: string;
  /** ⚡️ @state artifact */
  activeAssetId: string;
  /** 🎖️ @state artifact @child kind=s.stdio.semio */
  emblem?: ArtifactChild;
}

export interface ShootingCamera {
  position: [number, number, number];
  target: [number, number, number];
  zoom: number;
  fov: number;
  up?: [number, number, number];
  projection?: string;
}

export interface ShootingSavedCamera {
  id: string;
  label: string;
  camera: ShootingCamera;
}

export interface ShootingAsset {
  id: string;
  name: string;
  url: string;
  format: string;
  origin: [number, number, number];
  orientation?: [number, number, number, number];
  scale?: [number, number, number];
}

/** 🧩️ One ordered asset selected by a shot. */
export interface ShootingShotSource {
  assetId: string;
  opacity?: number;
  role?: "subject" | "cutter";
}

export interface ShootingShot {
  id: string;
  label: string;
  width: number;
  height: number;
  format: string;
  shape: string;
  background?: string;
  cameraId?: string;
  drawing?: ShootingDrawing;
  autoFit?: boolean;
  resolution?: number;
  scale?: number;
  sources?: ShootingShotSource[];
  section?: ShootingSection;
}

/** ✂️ The cut plane of a shot's plan or section drawing; the half space `normal` points to is removed. */
export interface ShootingSection {
  origin: [number, number, number];
  normal: [number, number, number];
  hatch: "none" | "solid" | "lines" | "cross";
  fill?: string;
}

export interface ShootingDrawing {
  background: boolean;
  fill: boolean;
  fillColor?: string;
  fillOpacity: number;
  visibleLines: boolean;
  hiddenLines: boolean;
  outlineLines: boolean;
  visibleColor: string;
  hiddenColor: string;
  outlineColor: string;
  visibleWidth: number;
  hiddenWidth: number;
  outlineWidth: number;
  sectionWidth?: number;
  lineEasing: number;
  creaseAngle: number;
  intersectionLines: boolean;
  fillStyle: ShootingFillStyle;
  fillTones: number;
  layerMappings: ShootingLayerMapping[];
}

export type ShootingFillStyle = "shaded" | "flat" | "tones";

export interface ShootingLayerMapping {
  source: string;
  target?: string;
  color?: string;
  width?: number;
  opacity?: number;
  fillColor?: string;
  visible: boolean;
}

export interface ShootingSun {
  enabled: boolean;
  azimuth: number;
  elevation: number;
  intensity: number;
  color: string;
}

export interface ShootingAmbient {
  intensity: number;
  color: string;
}

export interface ShootingShadow {
  enabled: boolean;
  opacity: number;
  softness: number;
}

export interface ShootingMaterial {
  color: string;
  metalness: number;
  roughness: number;
  emissive: string;
  emissiveIntensity: number;
  stroke: string;
}

export interface ShootingSceneLighting {
  background: string;
  sun: ShootingSun;
  ambient: ShootingAmbient;
  shadow: ShootingShadow;
  material: ShootingMaterial;
}
