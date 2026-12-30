/** 🖼️ Shooting viewer — Drawing window: typed twin of `🦀️.rs`. Read-only drawing of the shown shot with a shot chooser
 * held as the framework's `shots` selection. */

export interface ShootingViewDrawingViewModel {
  windowKindId: "shooting-view-drawing";
  bodyKey: "shooting.view.drawing";
  surfaceId: "shooting.view.drawing";
  shotDomainId: "shots";
}

export const SHOOTING_VIEW_DRAWING_WINDOW_KIND_ID = "shooting-view-drawing" as const;
export const SHOOTING_VIEW_DRAWING_BODY_KEY = "shooting.view.drawing" as const;
export const SHOOTING_VIEW_DRAWING_SURFACE_ID = "shooting.view.drawing" as const;
export const SHOOTING_VIEW_SHOT_DOMAIN_ID = "shots" as const;
