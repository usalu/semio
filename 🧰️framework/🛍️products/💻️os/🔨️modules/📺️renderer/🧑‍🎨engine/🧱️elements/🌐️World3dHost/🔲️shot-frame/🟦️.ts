import * as React from "react";

/** 📐️ A viewport or shot sheet measured in pixels. */
export type WorldShotExtentV1 = Readonly<{ width: number; height: number }>;

/** 🔲️ The largest box of the sheet's aspect a view holds: the shot frame drawn over it. `null` without a positive area. */
export function worldShotFrameV1(viewport: WorldShotExtentV1, sheet: WorldShotExtentV1): WorldShotExtentV1 | null {
  if (![viewport.width, viewport.height, sheet.width, sheet.height].every(value => Number.isFinite(value) && value > 0)) return null;
  const scale = Math.min(viewport.width / sheet.width, viewport.height / sheet.height);
  return { width: sheet.width * scale, height: sheet.height * scale };
}

/** 🔭️ What a view's zoom is multiplied by for a shot of `sheet` pixels to draw what the view's frame holds: a parallel
 * zoom counts pixels, a perspective zoom shares of the view's height. The native editor's `shot_zoom_factor` is its twin. */
export function worldShotZoomFactorV1(projection: "perspective" | "orthographic", viewport: WorldShotExtentV1, sheet: WorldShotExtentV1): number | null {
  const frame = worldShotFrameV1(viewport, sheet);
  return frame && (projection === "orthographic" ? sheet.width / frame.width : viewport.height / frame.height);
}

/** 🪟️ The zoom at which the frame of a view `now` holds what it held at `zoom` in the view it was `seen` in. */
export function worldShotZoomAtViewportV1(projection: "perspective" | "orthographic", zoom: number, seen: WorldShotExtentV1, now: WorldShotExtentV1, sheet: WorldShotExtentV1): number | null {
  const before = worldShotZoomFactorV1(projection, seen, sheet), after = worldShotZoomFactorV1(projection, now, sheet);
  return before === null || after === null ? null : (zoom * before) / after;
}

/** 🎞️ Matches the camera fit to the centered, aspect-preserving shot frame. */
export function worldShotFitLensV1(projection: "perspective" | "orthographic", viewport: WorldShotExtentV1, sheet: WorldShotExtentV1): Readonly<{ aspect: number; size: WorldShotExtentV1; zoom?: number }> | null {
  const size = worldShotFrameV1(viewport, sheet);
  return size && { aspect: sheet.width / sheet.height, size, ...(projection === "perspective" ? { zoom: size.height / viewport.height } : {}) };
}

/** 📏️ Reports each distinct positive viewport while a shot needs a camera update. */
export function useWorldShotViewportReportV1(ref: React.RefObject<HTMLElement | null>, enabled: boolean, report: () => void): void {
  const latest = React.useRef(report);
  latest.current = report;
  React.useEffect(() => {
    const host = ref.current;
    if (!enabled || !host) return;
    let active = true, width = 0, height = 0;
    const update = () => {
      if (!active) return;
      const nextWidth = host.clientWidth, nextHeight = host.clientHeight;
      if (nextWidth <= 0 || nextHeight <= 0 || (nextWidth === width && nextHeight === height)) return;
      width = nextWidth; height = nextHeight; latest.current();
    };
    const observer = typeof ResizeObserver === "undefined" ? undefined : new ResizeObserver(update);
    observer?.observe(host);
    host.ownerDocument.defaultView?.addEventListener("resize", update);
    update();
    return () => { active = false; observer?.disconnect(); host.ownerDocument.defaultView?.removeEventListener("resize", update); };
  }, [ref, enabled]);
}
