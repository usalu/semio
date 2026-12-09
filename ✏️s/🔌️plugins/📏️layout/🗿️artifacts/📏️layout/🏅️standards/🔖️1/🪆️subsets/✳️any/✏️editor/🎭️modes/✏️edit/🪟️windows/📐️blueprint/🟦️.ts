/** 📐️ Layout editor — Blueprint window: typed twin of `🦀️.rs`'s view-model. The window's persisted state is the generated
 * `LayoutWindowConfig` (`../🎚️config/🧬️schema/🟦️`); this twin only names the window kind, its body and its surface. */

import type { LayoutWindowConfig } from "../🎚️config/🧬️schema/🟦️";

/** ✏️ The Blueprint window's typed view-model — mirrors the Rust `render()` boundary's inputs. */
export interface LayoutBlueprintViewModel {
  windowKindId: "layout-blueprint";
  bodyKey: "layout.play.blueprint";
  surfaceId: "layout.play.blueprint";
  config: LayoutWindowConfig;
}

export const LAYOUT_PLAY_WINDOW_BLUEPRINT = "layout-blueprint" as const;
export const LAYOUT_PLAY_BODY_BLUEPRINT = "layout.play.blueprint" as const;
export const LAYOUT_PLAY_SURFACE_BLUEPRINT = "layout.play.blueprint" as const;
