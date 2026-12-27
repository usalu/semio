import { bootFrameworkOs } from "@semio-tech/framework-renderer-react";
import { createFrameworkOsHostPortsV1 } from "../🪝️host-ports/🟦️.ts";
import type { RendererBootInputV1 } from "./🟦️.ts";

/** ⚛️ Boots the React shell with the product's host ports. */
export async function bootActiveRendererV1({ options, rows, plugin, plugins, appId, appRole, locks, defaults, brand, siteNavigation }: RendererBootInputV1): Promise<{ dispose(): void }> {
  return bootFrameworkOs({ catalog: rows, plugin, plugins, surfaceSessionFactories: options.surfaceSessionFactories, appId, appRole, locks, defaults, brand, siteNavigation }, { backboneWorkerFactory: options.backboneWorkerFactory, documentServices: options.documentServices, hostPorts: createFrameworkOsHostPortsV1({ formatCatalog: options.formatCatalog, samples: options.samples }) }).catch((error) => {
    console.error("[TRACE] os-dev react boot failed", error);
    throw error;
  });
}
