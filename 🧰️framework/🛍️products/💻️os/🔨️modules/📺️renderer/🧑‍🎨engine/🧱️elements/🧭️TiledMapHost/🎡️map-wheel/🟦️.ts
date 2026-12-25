/** 🎡️ TiledMapHost wheel: the travel in CSS px one DOM wheel event hands the map engine, which zooms in proportion to it. */

/** 📏️ CSS px per unit of `deltaMode` pixel, line and page; three lines make one mouse notch. */
const UNIT_PX = [1, 40, 400];
/** 🤏️ A trackpad pinch arrives as a `ctrlKey` wheel with small deltas; it zooms faster. */
const PINCH_GAIN = 4;

export function mapWheelTravelPx({ deltaY, deltaMode, ctrlKey }: Pick<WheelEvent, "deltaY" | "deltaMode" | "ctrlKey">): number {
  return deltaY * (UNIT_PX[deltaMode] ?? 1) * (ctrlKey ? PINCH_GAIN : 1);
}
