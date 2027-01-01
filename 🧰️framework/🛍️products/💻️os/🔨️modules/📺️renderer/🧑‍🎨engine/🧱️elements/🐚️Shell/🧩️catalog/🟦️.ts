import { publishedModuleUrl } from "@semio-tech/framework/assets/published-page";
import { withDescriptorLivenessV1 } from "../../../🧬️schema/🧩️plugin-modules/🫀️liveness.ts";
import { fetchDescriptorManifest, resolvePlaygroundBoot, resolvePluginHostConfig, type PluginCatalog, type PluginCatalogTarget } from "@semio-tech/framework";
import { dependsOnToPluginDependencies, requiredDependencies } from "@semio-tech/framework-kernel/plugin-registry";
import { resolvePluginLoadOrder } from "@semio-tech/framework-kernel/plugin-graph";
import { admittedDescriptorDependenciesV1, assertDescriptorIdentityV1 } from "../../../🧬️schema/🧩️plugin-modules/🟦️.ts";
import type { PluginCatalogAdmissionV1 } from "@semio-tech/framework/plugin-catalog";
import { PlaygroundBootPlanner } from "@semio-tech/framework";
import type { CatalogAdmissionPortV1 } from "../../🏛️ShellHost/🪝️host-ports/🟦️.ts";

function publishedCatalog(catalog: PluginCatalog): PluginCatalog {
  return {
    ...catalog,
    moduleUrl: (pluginId) => publishedModuleUrl(catalog.moduleUrl(pluginId)),
    extensionModuleUrl: (pluginId) => publishedModuleUrl(catalog.extensionModuleUrl(pluginId)),
  };
}

/** 🐚️ Admits the exact per-mount inventory and configures the real React boot without generated defaults. */
export function resolveFrameworkOsCatalogConfigurationV1(admission: CatalogAdmissionPortV1 | undefined, input: unknown, variant: string | undefined, control: PluginCatalogAdmissionV1, refineDescriptors = false) {
  if (admission === undefined) throw new Error("plugin-catalog-invalid: the composition root supplied no catalog admission port");
  const rows = admission.admit(input, control);
  const catalog = publishedCatalog(admission.catalogOf(rows));
  const boot = new PlaygroundBootPlanner(catalog, variant ?? "", undefined, variant === undefined ? "all" : "variant").finish();
  const idle = variant === undefined && rows.targets.length === 0;
  const playground = catalog.playgrounds.find(row => row.variant === variant || row.aliases.includes(variant ?? ""));
  const refine = refineDescriptors && variant !== undefined && !(resolvePluginHostConfig(catalog, variant) && playground?.guests === undefined);
  if (!refine && ((!idle && boot.plugins.length === 0) || boot.dependencyErrors.length)) throw new Error("plugin-catalog-invalid: selected inventory dependency graph");
  return { rows, catalog, boot, idle };
}

/** 🛂️ Refines a variant’s boot from admitted descriptors without activating on-demand packages. */
export async function prepareDescriptorCatalogV1(input: PluginCatalog, variant: string, read: (id: string, url: string, signal?: AbortSignal, progress?: () => void) => Promise<Readonly<{ pluginId: string; version: string; dependencies?: unknown }>> = fetchDescriptorManifest, signal?: AbortSignal) {
  const catalog = publishedCatalog(input);
  const playground = catalog.playgrounds.find(row => row.variant === variant || row.aliases.includes(variant));
  if (!variant || (resolvePluginHostConfig(catalog, variant) !== undefined && playground?.guests === undefined)) return { catalog, boot: resolvePlaygroundBoot(catalog, variant) };
  const targets = [...catalog.plugins, ...catalog.extensions];
  const original = new Map(targets.map(row => [row.pluginId, row] as const));
  const admitted = new Map<string, Pick<PluginCatalogTarget, "descriptorDependencies" | "descriptorVersion">>();
  const projection = (masked: boolean): PluginCatalog => {
    const project = (row: PluginCatalogTarget): PluginCatalogTarget => ({ ...row, ...(admitted.get(row.pluginId) ?? (masked ? { descriptorDependencies: [] } : {})) });
    return { ...catalog, plugins: catalog.plugins.map(project), extensions: catalog.extensions.map(project) };
  };
  for (;;) {
    signal?.throwIfAborted();
    const planned = resolvePlaygroundBoot(projection(true), variant);
    if (!planned.plugins.length || planned.dependencyErrors.length) throw new Error("plugin-catalog-invalid: descriptor dependency graph");
    const pending = planned.plugins.filter(row => !admitted.has(row.pluginId));
    if (!pending.length) {
      const refined = projection(false), boot = resolvePlaygroundBoot(refined, variant);
      if (!boot.plugins.length || boot.dependencyErrors.length) throw new Error("plugin-catalog-invalid: descriptor dependency graph");
      const checked = resolvePluginLoadOrder(boot.plugins.map(row => ({ pluginId: row.pluginId, version: row.version, dependencies: requiredDependencies(row) })));
      if (checked.errors.length || checked.order.length !== boot.plugins.length) throw new Error("plugin-catalog-invalid: descriptor dependency graph");
      return { catalog: refined, boot };
    }
    for (let i = 0; i < pending.length; i += 4) {
      const batch = await Promise.all(pending.slice(i, i + 4).map(async row => {
        const manifest = await withDescriptorLivenessV1((readSignal, progress) => read(row.pluginId, row.moduleUrl, readSignal, progress), signal);
        signal?.throwIfAborted();
        assertDescriptorIdentityV1(manifest, row.pluginId);
        const edges = admittedDescriptorDependenciesV1(manifest);
        for (const edge of edges) if (edge.activation === "on-demand" && original.has(edge.pluginId) && !(original.get(edge.pluginId)?.activationEvents?.length)) throw new Error("plugin-catalog-invalid: on-demand dependency without activation events");
        const declared = (dependsOnToPluginDependencies(original.get(row.pluginId)?.dependsOn) ?? []).filter(edge => !edges.some(item => item.pluginId === edge.pluginId));
        return [row.pluginId, { descriptorDependencies: [...edges, ...declared], descriptorVersion: manifest.version }] as const;
      }));
      for (const [id, value] of batch) admitted.set(id, value);
    }
  }
}
