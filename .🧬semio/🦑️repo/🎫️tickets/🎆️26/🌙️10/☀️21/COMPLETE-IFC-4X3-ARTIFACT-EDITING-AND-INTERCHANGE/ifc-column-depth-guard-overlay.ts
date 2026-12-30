/** 🛡️ Requires the proven dimensions path for every column extrusion edit. */
export function applyColumnDepthGuard(source: string): string {
  const anchor = "  return { product: productId, item: item.id, ...depth, ...(section && { section }) };";
  if (source.split(anchor).length !== 2) throw Error("column.depth-guard-seam");
  return source.replace(anchor, '  if (product.name === "IFCCOLUMN" && !section) return undefined;\n' + anchor);
}
