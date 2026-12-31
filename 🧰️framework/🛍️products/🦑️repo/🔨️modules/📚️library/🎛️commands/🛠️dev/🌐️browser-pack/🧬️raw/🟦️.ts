import schema from "./🔣️.json" with { type: "json" };

/** 🔗️ Resolves the exact Vite owner for a product allowed by the raw export receipt. */
export function rawBrowserExportOwnerV1(product: string): string | undefined {
  return schema.oneOf.find(({ properties }) => properties.product.const === product)?.properties.owner.const;
}
