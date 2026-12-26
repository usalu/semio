import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import schema from "../🧬️schema/📤️export-request/🔣️.json" with { type: "json" };
import { publishedPageUrl } from "@semio-tech/framework/assets/published-page";
import { iconRenderPort, type IconRenderRequest } from "@semio-tech/ui-react";
import { meshAssetTransportUrl } from "@semio-tech/framework/assets/mesh";
import { MESH_DELIVERY_CATALOG } from "@semio-tech/framework/assets/mesh";
import { parseByteFileUrl } from "../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { validateExtent } from "../../../../../../../../🔨️modules/🔲️pixels/📦️packages/🟦️typescript/✍️editing/🟦️.ts";
import { pageByteFileSources } from "../../🌐️World3dHost/🫙️byte-file-source/🟦️.ts";

/** 🖼️ Renders preview and exported shots through one asset transport boundary. */
export async function renderIconRequest(request: IconRenderRequest, signal?: AbortSignal, progress?: Parameters<typeof iconRenderPort.render>[2], options?: Parameters<typeof iconRenderPort.render>[3]) {
  signal?.throwIfAborted();
  const errors = validateJsonSchemaSubset(schema, request);
  const sources = request.drawing?.layerMappings?.map((mapping) => mapping.source) ?? [];
  if (errors.length || new Set(sources).size !== sources.length) throw new Error("Icon render request does not match the export schema");
  validateExtent(request.width, request.height);
  const assetUrl = parseByteFileUrl(request.assetUrl) ? await pageByteFileSources.load(request.assetUrl) : publishedPageUrl(meshAssetTransportUrl(request.assetUrl, MESH_DELIVERY_CATALOG));
  signal?.throwIfAborted();
  return iconRenderPort.render({ ...request, assetUrl }, signal, progress, options);
}
