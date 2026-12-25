/** 🧬️ GisTerrainViewerWindowConfig */
export interface GisTerrainViewerWindowConfig {
  /** 📷️ @state config @owner window */
  cameraJson: string;
  /** 🖥️ @state config @owner window */
  display: { mode: "elevation" | "slope" | "aspect" | "hillshade"; ramp: "hypsometric" | "grayscale" | "viridis"; sunAzimuthDegrees: number; sunAltitudeDegrees: number };
}
