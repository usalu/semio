import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import schema from "../🧬️schema/📤️export-request/🔣️.json" with { type: "json" };
import { publishedPageUrl } from "@semio-tech/framework/assets/published-page";
import { iconRenderPort, type IconRenderExportResult, type IconRenderRequest, type IconRenderResult } from "@semio-tech/ui-react";
import { meshAssetTransportUrl } from "@semio-tech/framework/assets/mesh";
import { MESH_DELIVERY_CATALOG } from "@semio-tech/framework/assets/mesh";
import { parseByteFileUrl } from "../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { validateExtent } from "../../../../../../../../🔨️modules/🔲️pixels/📦️packages/🟦️typescript/✍️editing/🟦️.ts";
import { pageByteFileSources } from "../../🌐️World3dHost/🫙️byte-file-source/🟦️.ts";

type RenderProgress = Parameters<typeof iconRenderPort.render>[2];
type RenderOptions = Parameters<typeof iconRenderPort.render>[3];

/** 📋️ Validates the shot before the caller can use its geometry or open asset transport. */
export function prepareIconRenderRequest(value: unknown) {
  const errors = validateJsonSchemaSubset(schema, value);
  if (errors.length) throw new Error("Icon render request does not match the export schema");
  const request = value as IconRenderRequest;
  const layers = request.drawing?.layerMappings?.map(({ source }) => source) ?? [];
  const sources = request.sources?.map(({ id }) => id) ?? [];
  if (new Set(layers).size !== layers.length || new Set(sources).size !== sources.length) throw new Error("Icon render request does not match the export schema");
  validateExtent(request.width, request.height);
  return {
    request,
    render: (signal?: AbortSignal, progress?: RenderProgress, options?: RenderOptions) => renderWithResolvedAssets(request, signal, resolved => iconRenderPort.render(resolved, signal, progress, options)),
  };
}

/** 🖼️ Renders preview and exported shots through one asset transport boundary. */
export async function renderIconRequest(request: IconRenderRequest, signal?: AbortSignal, progress?: RenderProgress, options?: RenderOptions) {
  signal?.throwIfAborted();
  return prepareIconRenderRequest(request).render(signal, progress, options);
}

/** 📦️ Renders a file or clipboard payload through the same asset transport as a preview. */
export async function renderIconExportRequest(request: IconRenderRequest, signal?: AbortSignal, progress?: RenderProgress) {
  signal?.throwIfAborted();
  const prepared = prepareIconRenderRequest(request);
  return renderWithResolvedAssets<IconRenderExportResult | IconRenderResult>(prepared.request, signal, resolved => iconRenderPort.renderExport
    ? iconRenderPort.renderExport(resolved, signal, progress)
    : iconRenderPort.render(resolved, signal, progress));
}

async function renderWithResolvedAssets<Result>(request: IconRenderRequest, signal: AbortSignal | undefined, render: (resolved: IconRenderRequest) => Promise<Result>): Promise<Result> {
  signal?.throwIfAborted();
  const assemblyReads = request.sources && request.sources.length > 1 ? new AbortController() : null;
  const readSignal = assemblyReads && signal ? AbortSignal.any([signal, assemblyReads.signal]) : assemblyReads?.signal ?? signal;
  const urls = new Map<string, Promise<string>>();
  const releases: (() => void)[] = [];
  function resolveAsset(url: string): Promise<string> {
    const existing = urls.get(url);
    if (existing) return existing;
    let resolved: Promise<string>;
    if (parseByteFileUrl(url)) {
      releases.push(pageByteFileSources.retain(url));
      resolved = pageByteFileSources.load(url, readSignal);
    } else {
      resolved = Promise.resolve(publishedPageUrl(meshAssetTransportUrl(url, MESH_DELIVERY_CATALOG)));
    }
    urls.set(url, resolved);
    return resolved;
  }
  try {
    const resolved: IconRenderRequest = request.sources
      ? { ...request, sources: await Promise.all(request.sources.map(async (source) => ({ ...source, assetUrl: await resolveAsset(source.assetUrl) }))) }
      : { ...request, assetUrl: await resolveAsset(request.assetUrl) };
    signal?.throwIfAborted();
    return await render(resolved);
  } catch (error) {
    assemblyReads?.abort(error);
    throw error;
  } finally {
    for (const release of releases) release();
  }
}
