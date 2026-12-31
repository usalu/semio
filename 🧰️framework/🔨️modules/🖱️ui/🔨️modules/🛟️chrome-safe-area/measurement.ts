/** 📐️ Coalesces chrome geometry notifications into one measurement per browser frame. */
export function createChromeMeasurementV1(owner: Window, measure: () => void) {
  let frame: number | null = null;
  let live = true;
  return {
    schedule() {
      if (!live || frame !== null) return;
      frame = owner.requestAnimationFrame(() => {
        frame = null;
        if (live) measure();
      });
    },
    close() {
      live = false;
      if (frame !== null) owner.cancelAnimationFrame(frame);
      frame = null;
    },
  };
}
