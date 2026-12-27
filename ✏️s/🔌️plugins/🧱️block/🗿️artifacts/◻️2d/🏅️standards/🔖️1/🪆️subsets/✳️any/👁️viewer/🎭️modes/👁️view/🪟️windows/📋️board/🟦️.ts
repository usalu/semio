/** 📋️ Block 2D viewer board metadata and authored-kind view model. */

/** 👁️ One handle-kind catalog row, read straight off `Block2dSnapshot.handleKinds`. */
export interface Block2dViewHandleKind {
  id: string;
  label: string;
  color: string;
}

/** 👁️ One rim-handle template instance, read straight off `Block2dSnapshot.handles`. */
export interface Block2dViewHandle {
  id: string;
  handleKind: string;
  angleDegrees: number;
  radius: number;
}

/** 👁️ The board window's typed view-model — the TS mirror of the Rust `render()` boundary's inputs
 * (a bare `Block2dSnapshot`, no runtime/config state: a viewer has none of those). */
export interface Block2dViewBoardViewModel {
  windowKindId: "block2d-view-board";
  bodyKey: "block2d.view.board";
  surfaceId: "block2d.view.canvas2d/board";
  nodeKindLabel: string;
  handleKinds: Block2dViewHandleKind[];
  handles: Block2dViewHandle[];
}

export const BLOCK2D_VIEW_BOARD_WINDOW_KIND_ID = "block2d-view-board" as const;
export const BLOCK2D_VIEW_BOARD_BODY_KEY = "block2d.view.board" as const;
export const BLOCK2D_VIEW_BOARD_SURFACE_ID = "block2d.view.canvas2d/board" as const;
