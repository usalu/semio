/** 🧭 Selects the required startup outcome for a browser engine. */
export function startupMode(explicit: boolean, capabilities: Record<string, boolean>): "mount" | "unsupported" {
  return explicit || Object.values(capabilities).every(Boolean) ? "mount" : "unsupported";
}

/** 🔎️ Treats only Playwright's missing launch executable as a discovery skip. */
export function missingBrowserExecutable(error: unknown): boolean {
  const message = error instanceof Error ? error.message : String(error);
  return /^(?:browserType\.launch:\s*)?Executable doesn't exist at [^\r\n]+/u.test(message);
}

/** 🧬️ Requires JSPI and an actual raw-Deflate decode in the worker. */
export function workerSupportsStartup(value: unknown): boolean {
  if (typeof value !== "object" || value === null) return false;
  const {suspending, promising, deflate} = value as {suspending?: unknown; promising?: unknown; deflate?: unknown};
  return suspending === true && promising === true && deflate === true;
}
