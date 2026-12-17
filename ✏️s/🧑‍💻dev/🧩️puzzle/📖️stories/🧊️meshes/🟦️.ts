/** 🧊️ One scene mesh per distinct GLB the stories resolved from the framework mesh catalog, and a neutral box for the parts whose mesh identity the catalog does not name. Pure: the resolver comes in as data. */
export type PuzzleStoryMeshItem = { readonly id: string; readonly meshUrl?: string };
export type PuzzleStoryMesh = { readonly id: string; readonly url?: string };
export type PuzzleStoryMeshes = {
  readonly meshes: readonly PuzzleStoryMesh[];
  readonly meshIdOf: (itemId: string) => string;
  readonly unresolved: readonly string[];
};

const NEUTRAL_MESH_ID = "puzzle-neutral";

/** 🧊️ Groups `items` by the url `resolve` gives their mesh identity; an identity without a url, or with none resolved, falls back to the neutral mesh and is listed once in `unresolved`. */
export function puzzleStoryMeshesV1(items: readonly PuzzleStoryMeshItem[], resolve: (meshUrl: string | undefined) => string | null): PuzzleStoryMeshes {
  const byUrl = new Map<string, string>(), meshOf = new Map<string, string>(), unresolved = new Set<string>();
  for (const item of items) {
    const url = resolve(item.meshUrl);
    if (url === null) {
      if (item.meshUrl) unresolved.add(item.meshUrl);
      meshOf.set(item.id, NEUTRAL_MESH_ID);
      continue;
    }
    if (!byUrl.has(url)) byUrl.set(url, `puzzle-mesh-${byUrl.size}`);
    meshOf.set(item.id, byUrl.get(url)!);
  }
  const meshes: PuzzleStoryMesh[] = [...byUrl].map(([url, id]) => ({ id, url }));
  if ([...meshOf.values()].includes(NEUTRAL_MESH_ID)) meshes.push({ id: NEUTRAL_MESH_ID });
  return { meshes, meshIdOf: (itemId) => meshOf.get(itemId) ?? NEUTRAL_MESH_ID, unresolved: [...unresolved] };
}
