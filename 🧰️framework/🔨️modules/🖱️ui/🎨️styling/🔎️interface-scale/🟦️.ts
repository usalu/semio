/** 🔎️ The size of the whole interface as one device preference: allowed percent steps and the root font size they give. It scales text and controls sized in `rem`; canvas content follows its own camera and must not read it. Twin of `🦀️.rs`. */

export const INTERFACE_SCALE_STEPS = [75, 80, 90, 100, 110, 125, 150, 175, 200] as const;
export const INTERFACE_SCALE_DEFAULT = 100;
export const ROOT_FONT_SIZE_PX = 16;

/** 🗜️ The allowed step nearest to `percent`, halves upwards; the default for a value that is not finite. */
export function clampInterfaceScale(percent: number): number {
  if (!Number.isFinite(percent)) return INTERFACE_SCALE_DEFAULT;
  return INTERFACE_SCALE_STEPS.reduce<number>((best, step) => (Math.abs(step - percent) <= Math.abs(best - percent) ? step : best), INTERFACE_SCALE_STEPS[0]);
}

/** ➕️ The next larger step, or the largest. */
export function nextInterfaceScale(percent: number): number {
  return INTERFACE_SCALE_STEPS.find((step) => step > percent) ?? INTERFACE_SCALE_STEPS[INTERFACE_SCALE_STEPS.length - 1]!;
}

/** ➖️ The next smaller step, or the smallest. */
export function previousInterfaceScale(percent: number): number {
  return [...INTERFACE_SCALE_STEPS].reverse().find((step) => step < percent) ?? INTERFACE_SCALE_STEPS[0];
}

/** 🌳️ The root font size in CSS pixels of the step `percent` stands for. */
export function rootFontSize(percent: number): number {
  return (ROOT_FONT_SIZE_PX * clampInterfaceScale(percent)) / 100;
}
