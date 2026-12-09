/** 👁️ Layout editor — Preview window: typed twin of `🦀️.rs`'s view-model. The authoring app's own unchromed read-only
 * pane (separate from `👁️viewer/…/👁️preview`, which renders without the editor's `LayoutEngine`). Its persisted state is
 * the generated `LayoutPreviewWindowConfig` (`./🎚️config/🧬️schema/🟦️`), never the Blueprint window's config. */

import type { LayoutPreviewWindowConfig } from "./🎚️config/🧬️schema/🟦️";

/** 👁️ The Preview window's typed view-model — mirrors the Rust `render()` boundary's inputs. */
export interface LayoutPreviewViewModel {
  windowKindId: "layout-preview";
  bodyKey: "layout.play.preview";
  surfaceId: "layout.play.preview";
  config: LayoutPreviewWindowConfig;
}

export const LAYOUT_PLAY_WINDOW_PREVIEW = "layout-preview" as const;
export const LAYOUT_PLAY_BODY_PREVIEW = "layout.play.preview" as const;
export const LAYOUT_PLAY_SURFACE_PREVIEW = "layout.play.preview" as const;
