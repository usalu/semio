import { isAbsolute } from "node:path";

/** 🎛️ Parses the release staging mode and required paths. */
export function parseRasterStageArgs(args: string[]): { distribution: string; checkout: string; proofOnly: boolean; prepareOnly?: true; baseline?: string } {
  const [distribution, checkout, option, extra] = args;
  const proofOnly = option === "--proof-only", prepareOnly = option === "--prepare-only";
  const baseline = option?.startsWith("--baseline=") ? option.slice("--baseline=".length) : undefined;
  if (!distribution || !checkout || distribution.startsWith("--") || checkout.startsWith("--") || extra !== undefined || (option !== undefined && !proofOnly && !prepareOnly && !baseline)) {
    throw new Error("Provide the Raster release distribution and Pages checkout, optionally followed by --proof-only, --prepare-only or --baseline=<receipt.json>");
  }
  return { distribution, checkout, proofOnly, ...(prepareOnly ? {prepareOnly: true} : {}), ...(baseline ? { baseline } : {}) };
}

/** 🚦 Runs the full release gate before publication unless only a proof was requested. */
export async function completeRasterStage(proofOnly: boolean, actions: { clipboard(): Promise<void>; release(): Promise<void>; browser(engine: "firefox" | "webkit"): Promise<void>; evidence(): Promise<void>; publish(): Promise<void> }): Promise<void> {
  if (proofOnly) return;
  await actions.clipboard();
  await actions.release();
  await actions.browser("firefox");
  await actions.browser("webkit");
  await actions.evidence();
  await actions.publish();
}

/** 🗺️ Directs proof and release staging to the explicitly selected Pages path. */
export function rasterChainPagesArgs(stage: "proof" | "release", distribution: string, pages: string | undefined, baseline?: string): string[] {
  if (!pages || !isAbsolute(pages)) throw new Error("Provide an absolute Pages checkout path with --pages");
  if (baseline !== undefined && !isAbsolute(baseline)) throw new Error("Provide an absolute Pages receipt path with --baseline");
  return [distribution, pages, ...(stage === "proof" ? ["--proof-only"] : baseline ? [`--baseline=${baseline}`] : [])];
}
