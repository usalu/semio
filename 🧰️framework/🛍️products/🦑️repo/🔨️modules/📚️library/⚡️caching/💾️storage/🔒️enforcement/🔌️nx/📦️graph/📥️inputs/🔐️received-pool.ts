import { lstatSync } from "node:fs";
import { isAbsolute, resolve } from "node:path";

/** 🔐️ Requires the received native pool and its declared storage binding to remain owned and present. */
export function requireReceivedNxPoolV1(pool: string, expected: string, received: string | undefined): void {
  const fail = () => { throw new Error("Original received Nx pool required; retire the original invocation and its descendants"); };
  if (!isAbsolute(pool) || !isAbsolute(expected) || !received || !isAbsolute(received) || resolve(received) !== resolve(expected)) return fail();
  try { if (!lstatSync(pool).isDirectory()) return fail(); } catch { return fail(); }
}
