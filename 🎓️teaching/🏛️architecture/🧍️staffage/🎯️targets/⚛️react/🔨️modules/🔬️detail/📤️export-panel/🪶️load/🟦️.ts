let exportModule: Promise<typeof import("../🟦️.tsx")> | undefined;

/** 🪶️ Warms the export controls without probing a format or preparing the asset's geometry. */
export function warmAssetExports(): NonNullable<typeof exportModule> {
  return exportModule ??= import("../🟦️.tsx").catch((error: unknown) => { exportModule = undefined; throw error; });
}
