/** 👁️ Layout viewer Preview: read-only page content with an addressed page and camera. */

/** 👁️ One host canvas-2d layer, mirroring the Rust `host_layer` JSON shape. */
export interface LayoutViewPreviewLayer {
  id: string;
  segments: unknown;
  fill?: { color: [number, number, number, number] };
  stroke?: { color: [number, number, number, number]; width: number };
}

/** 👁️ The Preview window's page, camera and rendered canvas layers. */
export interface LayoutViewPreviewViewModel {
  windowKindId: "layout-view-preview";
  bodyKey: "layout.view.preview";
  surfaceId: "layout.view.preview";
  activePageId: string;
  camera: { x: number; y: number; zoom: number };
  layers: LayoutViewPreviewLayer[];
}

export const LAYOUT_VIEW_PREVIEW_WINDOW_KIND_ID = "layout-view-preview" as const;
export const LAYOUT_VIEW_PREVIEW_BODY_KEY = "layout.view.preview" as const;
export const LAYOUT_VIEW_PREVIEW_SURFACE_ID = "layout.view.preview" as const;
