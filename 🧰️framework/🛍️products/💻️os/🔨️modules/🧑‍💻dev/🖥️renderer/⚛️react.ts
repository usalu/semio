import { bootFrameworkOs } from "@semio-tech/framework-renderer-react";
import { configureHostPorts } from "@semio-tech/ui-react";
import { createFrameworkOsHostPortsV1 } from "../🪝️host-ports/🟦️.ts";
import type { RendererBootInputV1 } from "./🟦️.ts";

/** ⚛️ Boots the React shell with the product's host ports. */
export async function bootActiveRendererV1({ options, rows, plugin, plugins, appId, appRole, locks, defaults, brand, siteNavigation }: RendererBootInputV1): Promise<{ dispose(): void }> {
  const restore = options.exactSolidWorkerFactory ? configureHostPorts({ exactSolidWorkerFactory: options.exactSolidWorkerFactory }) : undefined;
  try {
    const mounted = await bootFrameworkOs({ catalog: rows, plugin, plugins, surfaceSessionFactories: options.surfaceSessionFactories, appId, appRole, locks, defaults, brand, siteNavigation }, { backboneWorkerFactory: options.backboneWorkerFactory, documentServices: options.documentServices, hostPorts: createFrameworkOsHostPortsV1({ formatCatalog: options.formatCatalog, samples: options.samples, product: options.product, exactSolidWorkerFactory: options.exactSolidWorkerFactory }) });
    let disposed = false;
    return { dispose() { if (disposed) return; disposed = true; try { mounted.dispose(); } finally { restore?.(); } } };
  } catch (error) {
    restore?.();
    console.error("[TRACE] os-dev react boot failed", error);
    throw error;
  }
}
