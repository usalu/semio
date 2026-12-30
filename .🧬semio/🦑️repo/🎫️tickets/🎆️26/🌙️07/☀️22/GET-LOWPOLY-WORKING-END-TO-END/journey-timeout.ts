/** ⏱️ Selects an explicitly supplied case budget without changing the other journeys. */
export function journeyTimeoutMs(name: string, fallback: number, override?: string): number {
  if (override === undefined) return fallback;
  const match = /^([a-z0-9][a-z0-9-]*):([1-9][0-9]*)$/u.exec(override);
  if (!match || !Number.isSafeInteger(Number(match[2]) * 1000)) throw new Error("Invalid case timeout");
  return match[1] === name ? Number(match[2]) * 1000 : fallback;
}
