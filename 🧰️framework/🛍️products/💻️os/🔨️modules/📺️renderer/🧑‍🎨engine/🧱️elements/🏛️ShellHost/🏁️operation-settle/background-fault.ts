/** 🧭️ Identifies background work invalidated by a newer document revision. */
export function backgroundWorkOvertakenV1(code: string): boolean {
  return code === "interactive-job.stale";
}
