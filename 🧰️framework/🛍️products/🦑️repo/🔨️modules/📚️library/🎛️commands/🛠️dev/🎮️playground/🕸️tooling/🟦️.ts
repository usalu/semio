/** 🧮️ Selects the browser toolchain only when an immediate engine needs production. */
export function browserWasmToolingRequiredV1(missingSources: number, missingRenderer: readonly string[]): boolean {
  return missingSources > 0 || missingRenderer.length > 0;
}

/** 🧰️ Runs the original owned preparation once when the selected engines require it. */
export async function prepareBrowserWasmToolingV1(required: boolean, prepareBinding: () => Promise<void>, prepareOptimizer: () => Promise<void>): Promise<void> {
  if (required) { await prepareBinding(); await prepareOptimizer(); }
}
