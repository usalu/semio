/** 👁️ Flow editor — Edit-mode Preview window: typed twin of `🦀️.rs`'s view-model, the shapes of the selected nodes, otherwise of every node with preview on. */

/** 👁️ The Preview window's typed view-model — mirrors the Rust `render_source()` boundary's inputs. */
export interface FlowPreviewViewModel {
  windowKindId: "flow-preview";
  bodyKey: "flow.play.preview";
  surfaceId: "flow.play.preview";
  previewOffNodeIds: readonly string[];
  selectedNodeIds: readonly string[];
}

export const FLOW_PLAY_WINDOW_PREVIEW = "flow-preview" as const;
export const FLOW_PLAY_BODY_PREVIEW = "flow.play.preview" as const;
export const FLOW_PLAY_SURFACE_PREVIEW = "flow.play.preview" as const;
