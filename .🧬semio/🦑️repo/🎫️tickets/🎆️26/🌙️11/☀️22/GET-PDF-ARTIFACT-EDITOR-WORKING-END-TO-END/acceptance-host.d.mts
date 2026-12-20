/** 🧭️ Selects a verified official host when its explicit URL is configured. */
export function officialHost(env: Readonly<Record<string, string | undefined>>): { url: string; proof: string; instance: string; jobs: 1; cut: { module: string; sourceRoot: string } } | undefined;

/** 🩺 Waits for a successful response within the official host readiness window. */
export function waitForOfficialHost(url: string, signal: AbortSignal, timeoutMs?: number): Promise<void>;

/** 🧾️ Requires one successful browser delivery proof from each official locale. */
export function officialReceiptsComplete(verdicts: readonly { suite: string; step: string; pass: boolean; evidence?: unknown }[], suite?: string): boolean;
