// 🧮️ How a component's link runs on a host that may never have its peak free: what it reserves, whether it runs alone and when it starts; and whether the heavy block may begin with the swap as full as it is. test-wave.mjs runs both with made-up hosts.
// Six link threads for every link: note's heavy link took 668 s with 2 (peak footprint 6053 MB, swapping) against 257 s with 6, so fewer threads do not lower the peak and keep the memory taken longer.
export const linkLimits = {least: 1536, most: 3072, startAvailable: 6144, waitMinutes: 10, threads: 6, swapMiB: 6144}

/** peakMiB: the link's known or expected peak; spareMiB: what the governor can grant now; availableMiB: available memory. */
export function planLink({peakMiB, spareMiB, availableMiB, waitedMinutes}, limits = linkLimits) {
  const heavy = peakMiB > limits.most
  if (heavy && availableMiB < limits.startAvailable && waitedMinutes < limits.waitMinutes) return {action: 'wait', alone: true}
  return {action: 'link', alone: heavy, reserveMiB: Math.max(limits.least, Math.min(limits.most, peakMiB, spareMiB)), threads: limits.threads, anyway: heavy && availableMiB < limits.startAvailable}
}

/** 🔃️ Whether the heavy block waits for the swap to drain: at most the same ten minutes. */
export const swapHolds = ({usedMiB, waitedMinutes}, limits = linkLimits) => usedMiB > limits.swapMiB && waitedMinutes < limits.waitMinutes

/** The used swap of macOS's `sysctl vm.swapusage` line in MiB, 0 where it names none. */
export const swapUsedMiB = text => Number(/used = ([\d.]+)M/u.exec(text)?.[1] ?? 0)
