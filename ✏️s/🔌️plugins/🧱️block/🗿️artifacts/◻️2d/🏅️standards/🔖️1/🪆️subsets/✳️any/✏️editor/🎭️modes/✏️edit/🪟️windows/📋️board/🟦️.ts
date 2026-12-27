/** 📋️ Block 2D editor board metadata and authored-kind view model. */

/** ✏️ The board window's typed view-model — mirrors the Rust `render()` boundary's inputs. */
export interface Block2dBoardViewModel {
  windowKindId: "block2d-board";
  bodyKey: "block2d.play.board";
  surfaceId: "block2d.play.canvas2d/board";
  nodeKindLabel: string;
  handleKindCount: number;
  handleCount: number;
}

export const BLOCK2D_BOARD_WINDOW_KIND_ID = "block2d-board" as const;
export const BLOCK2D_BOARD_BODY_KEY = "block2d.play.board" as const;
export const BLOCK2D_BOARD_SURFACE_ID = "block2d.play.canvas2d/board" as const;
