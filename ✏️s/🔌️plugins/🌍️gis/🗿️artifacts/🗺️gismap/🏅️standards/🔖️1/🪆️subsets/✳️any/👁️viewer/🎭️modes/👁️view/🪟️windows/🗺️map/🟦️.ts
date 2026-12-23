/** 🗺️ GIS map viewer — Map window: typed twin of `🦀️.rs`'s view-model, the retained read-only view of one window. */

/** 👁️ The Map window's typed view-model — the TS mirror of the Rust `render()` boundary's inputs. */
export interface GisMapViewMapViewModel {
  windowKindId: "gis2d-view-map";
  bodyKey: "gis2d.view.map";
  cameraJson: string;
  hiddenLayers: string[];
  renderMode: "image" | "vector" | "combined";
  vectorStyle: "colored" | "figureGround" | "invertedFigure";
  lodMode: string;
}

export const GIS2D_VIEW_MAP_WINDOW_KIND_ID = "gis2d-view-map" as const;
export const GIS2D_VIEW_MAP_BODY_KEY = "gis2d.view.map" as const;
