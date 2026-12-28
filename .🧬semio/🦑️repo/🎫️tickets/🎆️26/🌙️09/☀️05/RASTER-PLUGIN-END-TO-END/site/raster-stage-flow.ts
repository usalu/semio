/** 🎛️ Parses the release staging mode and required paths. */
export function parseRasterStageArgs(args: string[]): { distribution: string; checkout: string; proofOnly: boolean; baseline?: string } {
  const [distribution, checkout, option, extra] = args;
  const proofOnly = option === "--proof-only";
  const baseline = option?.startsWith("--baseline=") ? option.slice("--baseline=".length) : undefined;
  if (!distribution || !checkout || distribution.startsWith("--") || checkout.startsWith("--") || extra !== undefined || (option !== undefined && !proofOnly && !baseline)) {
    throw new Error("Provide the Raster release distribution and Pages checkout, optionally followed by --proof-only or --baseline=<receipt.json>");
  }
  return { distribution, checkout, proofOnly, ...(baseline ? { baseline } : {}) };
}

/** 🚦 Runs the full release gate before publication unless only a proof was requested. */
export async function completeRasterStage(proofOnly: boolean, actions: { clipboard(): Promise<void>; release(): Promise<void>; evidence(): Promise<void>; publish(): Promise<void> }): Promise<void> {
  if (proofOnly) return;
  await actions.clipboard();
  await actions.release();
  await actions.evidence();
  await actions.publish();
}
