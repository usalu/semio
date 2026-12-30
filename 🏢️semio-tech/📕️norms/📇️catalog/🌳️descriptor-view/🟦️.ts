import { posix } from "node:path";
import { registryCatalogInputView } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";
import { TAXONOMY } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import { normsCatalogPublicationV1 } from "../🟦️.ts";

/** 🌳️ Reads authored inputs from the captured tree and admits substitutions only for the six managed JSON descriptors. */
export function normsCatalogDescriptorViewV1(sourceRoot: string, descriptors?: ReadonlyMap<string, Uint8Array>) {
  const source = registryCatalogInputView(sourceRoot, TAXONOMY);
  if (!descriptors) return source;
  const allowed = normsCatalogPublicationV1().contributions.flatMap(row => row.packageRoots).map(root => `${root}/🔣️.json`);
  if (descriptors.size !== allowed.length || allowed.some(path => !descriptors.has(path))) throw Error("Exact Norms catalog descriptor roster required");
  const overlay = new Map(allowed.map(path => {
    const kind = source.kind(path);
    if (source.kind(posix.dirname(path)) !== "directory" || kind !== null && kind !== "file") throw Error(`Invalid Norms descriptor source path: ${path}`);
    return [path, Uint8Array.from(descriptors.get(path)!)] as const;
  }));
  return {
    ...source,
    kind: (path: string) => overlay.has(path) ? "file" as const : source.kind(path),
    readBytes: (path: string) => overlay.get(path)?.slice() ?? source.readBytes(path),
    readText: (path: string) => {
      const bytes = overlay.get(path);
      return bytes ? new TextDecoder("utf-8", { fatal: true }).decode(bytes) : source.readText(path);
    },
  };
}
