/** 🧭 Selects the required startup outcome for a browser engine. */
export function startupMode(explicit: boolean, capabilities: Record<string, boolean>): "mount" | "unsupported" {
  return explicit || Object.values(capabilities).every(Boolean) ? "mount" : "unsupported";
}

/** 🔎️ Treats only Playwright's missing launch executable as a discovery skip. */
export function missingBrowserExecutable(error: unknown): boolean {
  const message = error instanceof Error ? error.message : String(error);
  return /^(?:browserType\.launch:\s*)?Executable doesn't exist at [^\r\n]+/u.test(message);
}

/** 🧬️ Requires both JSPI functions in the worker's own global. */
export function workerSupportsJspi(value: unknown): boolean {
  return typeof value === "object" && value !== null && (value as {suspending?: unknown}).suspending === true && (value as {promising?: unknown}).promising === true;
}
