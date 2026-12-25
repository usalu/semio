/** 🧬️ Everything a viewer Model window chooses to show; `selectedCamera` is empty for none. */
export interface RemodelingViewerShow {
  mesh: boolean;
  dense: boolean;
  sparse: boolean;
  cameras: boolean;
  gcps: boolean;
  display: "solid" | "wireframe" | "textured" | "normals";
  selectedCamera: string;
  viewing: boolean;
  pointColours: "photo" | "error" | "views";
  framePicture: "photo" | "depth" | "confidence" | "matches";
  depthView: number;
  matchPair: number;
  matchNumber: number;
}

/** 🧬️ Exact Remodeling viewer Model window configuration. */
export interface RemodelingViewerWindowConfig {
  show: RemodelingViewerShow;
}

/** 🧬️ A change to one viewer Model window. */
export type RemodelingViewerWindowConfigMutation = { kind: "set-show"; show: RemodelingViewerShow };
