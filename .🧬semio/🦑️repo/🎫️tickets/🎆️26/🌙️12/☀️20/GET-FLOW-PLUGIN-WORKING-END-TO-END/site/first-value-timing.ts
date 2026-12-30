/** ⏱️ Measures one value observation against its own navigation time origin. */
export function navigationToValueMsV1(navigationStartMs: number | null, observedMs: number | null): number | null {
  return navigationStartMs === null || observedMs === null || !Number.isFinite(navigationStartMs) || !Number.isFinite(observedMs) || navigationStartMs < 0 || observedMs < navigationStartMs ? null : observedMs - navigationStartMs;
}
