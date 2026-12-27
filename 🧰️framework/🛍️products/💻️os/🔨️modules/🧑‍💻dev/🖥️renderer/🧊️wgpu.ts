import { bootFrameworkOsWgpu } from "@semio-tech/framework-renderer-wgpu";
import type { RendererBootInputV1 } from "./🟦️.ts";

/** 🧊️ Boots the WGPU shell and exposes its disposal handle. */
export async function bootActiveRendererV1({ options, rows, plugin, appId, appRole, locks, defaults, brand }: RendererBootInputV1): Promise<{ dispose(): void }> {
  const mounted = await bootFrameworkOsWgpu({ catalog: rows, plugin: plugin || undefined, appId, appRole, locks, defaults, brand: brand?.id, formatCatalog: options.formatCatalog }, { frameWorkerUrl: "/🎞️frame-worker.js/🟨️.js", pageBindings: true });
  return { dispose: () => { void mounted(); } };
}
