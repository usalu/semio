/** 🧊️ Public mesh identity to the url a bundler emitted for the catalog's source file, so a Storybook scope that cannot declare the `/mesh` transport route still hands a host a loadable GLB. Pure: the emitted urls come in as data. */
import { resolveMeshAsset, type MeshDeliveryCatalog } from "../🟦️.ts";

/** 🧊️ `null` for no identity, for an identity the catalog does not name and for a named source that was not emitted; a non-`/mesh/` url passes through. */
export function meshSourceUrlV1(meshUrl: string | undefined, catalog: MeshDeliveryCatalog, urlsBySource: Readonly<Record<string, string>>): string | null {
  if (meshUrl === undefined || meshUrl === "") return null;
  if (!meshUrl.startsWith("/mesh/")) return meshUrl;
  try {
    return urlsBySource[resolveMeshAsset(meshUrl, catalog).source] ?? null;
  } catch {
    return null;
  }
}
