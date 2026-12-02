/** 🧍️ Compiles a staffage figure for transfer as a neutral model and its material identities. */
import type { ModelDocument, Operation } from "@semio-tech/framework-3d-js/model";
import type { Control, FigureMaterial, FigureSource, FigureSurface } from "../🟦️.ts";
import { figureDocumentOf, figureQualityOf, figureSolidsOf, figureSurfaceGroupsOf, figureVolumeOf, type Asset } from "../🔌️staffage/🟦️.ts";

/** 🧩️ Material identities associated with the compiled geometry surface IDs. */
const surfacesOfAsset = (asset: Asset, scale: number): Record<string, FigureSurface> => {
  const list = figureSolidsOf(figureVolumeOf(asset.volumes, scale, asset.id), "body"), solids = new Map(list.map((s) => [s.id, s])), materials = new Map<string, FigureMaterial>(asset.materials.map((m) => [m.id, m as unknown as FigureMaterial]));
  const byId = new Map<string, FigureSurface>();
  for (const group of figureSurfaceGroupsOf(list).surfaces) {
    const material = materials.get(solids.get(group.solids[0]!)!.material);
    if (material) byId.set(group.id, { material, tone: group.tone, bone: group.bone });
  }
  return Object.fromEntries(byId);
};

/** 📦️ A portable figure ready for tessellation and playback. The neutral document contains geometry and animation channels; materials retain their authored identities for team colours. */
export interface CompiledFigure {
  readonly schema: "semio.volleyball.figure/v1";
  readonly key: string;
  readonly assetId: string;
  readonly scale: number;
  readonly heightM: number;
  readonly quality: ReturnType<typeof figureQualityOf>;
  readonly document: ModelDocument;
  readonly surfaces: Readonly<Record<string, FigureSurface>>;
  readonly mirrored: readonly string[];
}

/** 🎞️ Native model sampling rate used by the volleyball figure bake. */
export const FIGURE_BAKE_HZ = 60;

export const requestOf = (source: FigureSource) => {
  const scale = source.scale ?? 200, style = source.style ?? "realistic";
  const clips = source.clips === undefined || source.clips === "all" ? source.asset.clips.map((c) => c.id) : [...source.clips];
  const mirrored = source.mirrored === "all" ? clips : (source.mirrored ?? []).filter((c) => clips.includes(c));
  const options = { scale, clipFps: FIGURE_BAKE_HZ, view: "light-solid" as const, style, ...(source.styling ? { styling: source.styling } : {}), poses: [...(source.poses ?? [])], clips };
  const key = JSON.stringify([source.asset.id, scale, style, [...clips].sort(), [...mirrored].sort(), [...options.poses].sort()]);
  return { key, options, mirrored };
};

/** 🏗️ Compiles a staffage asset into the neutral figure document that a static site can ship directly. */
export async function compileFigure(source: FigureSource, control: Control = {}): Promise<CompiledFigure> {
  const { key, options, mirrored } = requestOf(source);
  const operation: Operation = { report: f => control.onProgress?.(f, "model"), cancelled: () => control.signal?.aborted === true };
  const document = await figureDocumentOf(source.asset, options, operation).catch(error => {
    if (control.signal?.aborted) throw control.signal.reason;
    throw error;
  });
  return { schema: "semio.volleyball.figure/v1", key, document, mirrored, assetId: source.asset.id, scale: options.scale, heightM: source.asset.dimensions.heightM,
    quality: figureQualityOf(source.asset, options.scale), surfaces: source.styling ? {} : surfacesOfAsset(source.asset, options.scale) };
}
