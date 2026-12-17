/// <reference types="vite/client" />
/** 🧊️ The Vite wiring of {@link ../🟦️.ts | meshSourceUrlV1}: every GLB the mesh catalog can name, emitted as an asset url keyed by its repository-relative source path. */
import { MESH_DELIVERY_CATALOG } from "../../📇️catalog/🟦️.ts";
import { meshSourceUrlV1 } from "../🟦️.ts";

const ASSETS_ROOT = "🧰️framework/🔨️modules/🖼️assets/";

const emitted: Readonly<Record<string, string>> = Object.fromEntries(
  Object.entries({
    ...import.meta.glob("../../../🏚️abbau-aufbau/*.glb", { query: "?url", import: "default", eager: true }),
    ...import.meta.glob("../../../🌱️metabolism/🎨️representation/**/*.glb", { query: "?url", import: "default", eager: true }),
  }).map(([key, url]) => [ASSETS_ROOT + key.replace(/^(\.\.\/)+/, ""), String(url)]),
);

/** 🧊️ The emitted url of a public mesh identity, or `null` when the framework mesh catalog names no emitted GLB for it. */
export function storyMeshUrlV1(meshUrl: string | undefined): string | null {
  return meshSourceUrlV1(meshUrl, MESH_DELIVERY_CATALOG, emitted);
}
