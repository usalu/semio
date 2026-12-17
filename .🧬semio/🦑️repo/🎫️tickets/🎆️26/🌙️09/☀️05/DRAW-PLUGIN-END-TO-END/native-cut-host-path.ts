import { isAbsolute, join, relative, resolve, sep } from "node:path";

const root = process.cwd();
const { sourceCutProductsRootV1 } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts"));
const { publishedCargoArtifactDirectoryV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📤️published/🟦️.ts"));

/** 🧭 Projects cut-keyed compiler publication DATA; the caller must retain and verify its issued cut and compiler store. */
export function nativeCutHostDirectoryV1(backing: string, manifest: string, mode: "prototype" | "release", sourceDigest: string): string {
  if (!isAbsolute(manifest) || resolve(manifest) !== manifest) throw Error("Canonical absolute manifest required");
  const cut = sourceCutProductsRootV1(backing, { version: 1, sourceDigest });
  const path = publishedCargoArtifactDirectoryV1(cut, manifest, mode);
  const inside = relative(cut, path);
  if (!inside || isAbsolute(inside) || inside === ".." || inside.startsWith(".." + sep) || path.length > 256) throw Error("Bounded cut publication path required");
  return path;
}
