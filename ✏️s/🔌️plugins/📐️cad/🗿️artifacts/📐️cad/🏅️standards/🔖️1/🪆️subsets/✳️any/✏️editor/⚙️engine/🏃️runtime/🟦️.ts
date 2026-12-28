// #region 🧭️Header
/** 🚀️ `@semio-tech/cad-js/runtime` — CAD composition root: assets glob + module registration. */
// #endregion 🧭️Header

import { ephemeralBox, ephemeralMap, subscribeProgramContributionsInstalledV1 } from "@semio-tech/framework";
import type { ProgramContributionEntry, ProgramContributionsInstalledV1 } from "@semio-tech/framework";
import { registerModelDefinitionAssets, type ModelDefinitionAssetModules } from "@semio-tech/s-spatial-kernel-ts/geometry/definition-catalog";
import * as spatialShape from "@semio-tech/cad-js-module-spatial-shape";
import * as aecBuilding from "@semio-tech/cad-js-module-aec-building";
import * as aecBuildingEnergy from "@semio-tech/cad-js-module-aec-building-energy";
import * as aecBuildingStructure from "@semio-tech/cad-js-module-aec-building-structure";

// #region 🧩️Contributions
export const CAD_PLAY_APP_ID = "cad-play";
export const CAD_PLUGIN_ID = "cad";
export const CAD_EDITOR_RECEIVER_APP_ID = "s.cad.cad@1/*#editor";

/** 📋️ Declarative computer/import metadata carried in the `cadComputer` `TopicContribution` payload's
 * `computersJson` field (ex `Contribution::CadComputer.computersJson`, pre open-contribution-mechanism migration). */
export type CadComputersManifest = {
  modelDefinitionIds: string[];
  statComputers: string[];
  propertyComputers: string[];
  importProfiles: readonly {
    modelDefinitionId: string;
    layerTypology: Record<string, string>;
    fallbackTypology: string;
    preferPresentationLayers?: boolean;
    presentationGeometry?: string;
    namespacedDomain?: string;
  }[];
  transformationAppliers: string[];
};

const CAD_MODULE_REGISTRARS: Readonly<Record<string, () => () => void>> = {
  "spatial-shape": () => spatialShape.register(),
  "aec-building": () => aecBuilding.register(),
  "aec-building-energy": () => aecBuildingEnergy.register(),
  "aec-building-structure": () => aecBuildingStructure.register(),
};

const cadContributionModulesByReceiver = ephemeralMap<string, Set<string>>("s.plugins.cad.modules.runtime.component.ts.cadContributionModulesByReceiver");
const cadContributionModuleReferences = ephemeralMap<string, { count: number; dispose: () => void }>("s.plugins.cad.modules.runtime.component.ts.cadContributionModuleReferences");

/** 🗂️ `cad.computer` open-`TopicContribution` payload shape — mirrors Rust `CadComputerTopicPayload` (`💡️inferences/🦀️.rs`). */
const CAD_COMPUTER_TOPIC = "cad.computer";

type CadComputerTopicPayload = {
  readonly appId: string;
  readonly moduleId: string;
  readonly computersJson: string;
};

/** 🚢️ Default shipped `ProgramContributionEntry[]` JSON when the host has not pushed contributions yet. */
export function shippedCadComputerContributionsJson(): string {
  const entries: ProgramContributionEntry[] = [
    {
      pluginId: "cad-extension-spatial-shape",
      topicContribution: {
        topic: CAD_COMPUTER_TOPIC,
        payload: {
          appId: CAD_PLAY_APP_ID,
          moduleId: "spatial-shape",
          computersJson: JSON.stringify({
            modelDefinitionIds: ["spatial.shape"],
            statComputers: ["spatial.shape.geometry"],
            propertyComputers: ["spatial.shape.volume"],
            importProfiles: [],
            transformationAppliers: [],
          } satisfies CadComputersManifest),
        } satisfies CadComputerTopicPayload,
      },
    },
    {
      pluginId: "cad-extension-aec-building",
      topicContribution: {
        topic: CAD_COMPUTER_TOPIC,
        payload: {
          appId: CAD_PLAY_APP_ID,
          moduleId: "aec-building",
          computersJson: JSON.stringify({
            modelDefinitionIds: ["aec.building"],
            statComputers: [],
            propertyComputers: [],
            importProfiles: [{ modelDefinitionId: "aec.building", layerTypology: {}, fallbackTypology: "building.building.slab" }],
            transformationAppliers: [],
          } satisfies CadComputersManifest),
        } satisfies CadComputerTopicPayload,
      },
    },
    {
      pluginId: "cad-extension-aec-building-energy",
      topicContribution: {
        topic: CAD_COMPUTER_TOPIC,
        payload: {
          appId: CAD_PLAY_APP_ID,
          moduleId: "aec-building-energy",
          computersJson: JSON.stringify({
            modelDefinitionIds: ["aec.building.energy"],
            statComputers: ["energy.demand"],
            propertyComputers: ["energy.heatedvolume"],
            importProfiles: [],
            transformationAppliers: [],
          } satisfies CadComputersManifest),
        } satisfies CadComputerTopicPayload,
      },
    },
    {
      pluginId: "cad-extension-aec-building-structure",
      topicContribution: {
        topic: CAD_COMPUTER_TOPIC,
        payload: {
          appId: CAD_PLAY_APP_ID,
          moduleId: "aec-building-structure",
          computersJson: JSON.stringify({
            modelDefinitionIds: ["aec.building.structure"],
            statComputers: ["structure.stability"],
            propertyComputers: [],
            importProfiles: [],
            transformationAppliers: ["aec.building.structure/from_building"],
          } satisfies CadComputersManifest),
        } satisfies CadComputerTopicPayload,
      },
    },
  ];
  return JSON.stringify(entries);
}

/** 🧩️ Applies `cad.computer` contributions by `moduleId` via existing cad-js `register()` hooks. */
export function syncCadComputerContributions(contributionsJson: string, receiver = { pluginId: CAD_PLUGIN_ID, appId: "cad-runtime-bootstrap", instanceId: 0 }): boolean {
  let entries: ProgramContributionEntry[];
  try {
    entries = JSON.parse(contributionsJson) as ProgramContributionEntry[];
  } catch {
    return false;
  }
  if (!Array.isArray(entries)) return false;
  const desired = new Set<string>();
  for (const entry of entries) {
    if (!entry || typeof entry !== "object") continue;
    const { pluginId, topicContribution } = entry;
    if (topicContribution?.topic !== CAD_COMPUTER_TOPIC) continue;
    const payload = topicContribution.payload as Partial<CadComputerTopicPayload> | null;
    if (!payload || payload.appId !== CAD_PLAY_APP_ID || typeof payload.moduleId !== "string") continue;
    const expectedPluginId = `cad-extension-${payload.moduleId}`;
    if (pluginId !== expectedPluginId || !Object.hasOwn(CAD_MODULE_REGISTRARS, payload.moduleId)) continue;
    desired.add(payload.moduleId);
  }
  const key = JSON.stringify([receiver.pluginId, receiver.appId, receiver.instanceId]);
  const previous = cadContributionModulesByReceiver.get(key) ?? new Set<string>();
  for (const moduleId of previous) {
    if (desired.has(moduleId)) continue;
    const active = cadContributionModuleReferences.get(moduleId);
    if (!active) continue;
    active.count -= 1;
    if (active.count === 0) {
      active.dispose();
      cadContributionModuleReferences.delete(moduleId);
    }
  }
  for (const moduleId of desired) {
    if (previous.has(moduleId)) continue;
    const active = cadContributionModuleReferences.get(moduleId);
    if (active) active.count += 1;
    else cadContributionModuleReferences.set(moduleId, { count: 1, dispose: CAD_MODULE_REGISTRARS[moduleId]!() });
  }
  if (desired.size) cadContributionModulesByReceiver.set(key, desired);
  else cadContributionModulesByReceiver.delete(key);
  return true;
}

export function applyCadContributionsInstalledV1(detail: ProgramContributionsInstalledV1): boolean {
  if (detail.receiver.pluginId !== CAD_PLUGIN_ID || detail.receiver.appId !== CAD_EDITOR_RECEIVER_APP_ID) return false;
  return syncCadComputerContributions(detail.json, detail.receiver);
}

const cadContributionReceiverTargets = new WeakSet<EventTarget>();

export function installCadContributionsReceiverV1(target: EventTarget): void {
  if (cadContributionReceiverTargets.has(target)) return;
  cadContributionReceiverTargets.add(target);
  subscribeProgramContributionsInstalledV1(target, applyCadContributionsInstalledV1);
}
// #endregion 🧩️Contributions

// #region 📥️ModelDefinitionAssets
const emptyModelDefinitionAssets = (): ModelDefinitionAssetModules => ({
  typologies: {},
  actions: {},
  interactions: {},
  manifests: {},
  extensions: {},
  attributes: {},
  propertyDefinitions: {},
  properties: {},
  statDefinitions: {},
  transformations: {},
});

const shippedModelDefinitionAssetsCache = ephemeralBox<ModelDefinitionAssetModules | null>("s.plugins.cad.modules.runtime.component.ts.shippedModelDefinitionAssetsCache", null);

function shippedModelDefinitionAssets(): ModelDefinitionAssetModules {
  if (shippedModelDefinitionAssetsCache.current) return shippedModelDefinitionAssetsCache.current;
  let assets: ModelDefinitionAssetModules;
  try {
    assets = {
      typologies: import.meta.glob(["../../../📚️examples/🖼️assets/🏗️modelDefinitions/**/🗂️typologies/**/🔣️typology.json"], {
        eager: true,
        import: "default",
      }) as Record<string, unknown>,
      actions: import.meta.glob("../../../📚️examples/🖼️assets/🏗️modelDefinitions/**/🎬️actions/*.json", { eager: true, import: "default" }) as Record<string, unknown>,
      interactions: import.meta.glob("../../../📚️examples/🖼️assets/🏗️modelDefinitions/**/🕹️interactions/*.json", { eager: true, import: "default" }) as Record<string, unknown>,
      manifests: import.meta.glob("../../../📚️examples/🖼️assets/🏗️modelDefinitions/**/🔣️modelDefinition.json", { eager: true, import: "default" }) as Record<string, unknown>,
      extensions: import.meta.glob("../../../📚️examples/🖼️assets/🏗️modelDefinitions/**/🔣️extension.json", { eager: true, import: "default" }) as Record<string, unknown>,
      attributes: import.meta.glob("../../../📚️examples/🖼️assets/🏗️modelDefinitions/**/🏷️attributeDefinitions/*.json", { eager: true, import: "default" }) as Record<string, unknown>,
      propertyDefinitions: import.meta.glob(["../../../📚️examples/🖼️assets/🏗️modelDefinitions/**/🔧️propertyDefinitions/*.json", "../../../📚️examples/🖼️assets/🏗️modelDefinitions/**/🏷️propertyKinds/*.json"], { eager: true, import: "default" }) as Record<string, unknown>,
      properties: import.meta.glob(["../../../📚️examples/🖼️assets/🏗️modelDefinitions/**/🏷️properties/*.json", "../../../📚️examples/🖼️assets/🏗️modelDefinitions/**/🔧️properties/*.json"], { eager: true, import: "default" }) as Record<string, unknown>,
      statDefinitions: import.meta.glob("../../../📚️examples/🖼️assets/🏗️modelDefinitions/**/📊️statDefinitions/*.json", { eager: true, import: "default" }) as Record<string, unknown>,
      transformations: import.meta.glob("../../../📚️examples/🖼️assets/🏗️modelDefinitions/**/🔀️transformations/**/*.json", { eager: true, import: "default" }) as Record<string, unknown>,
    };
  } catch (error) {
    if (!(error instanceof TypeError) || !/glob/.test(error.message)) throw error;
    shippedModelDefinitionAssetsCache.current = emptyModelDefinitionAssets();
    return shippedModelDefinitionAssetsCache.current;
  }
  if (Object.keys(assets.manifests).length === 0) throw new Error("cad.model-definition-assets-missing: the bundler resolved the model-definition asset globs to no manifests");
  shippedModelDefinitionAssetsCache.current = assets;
  return assets;
}
// #endregion 📥️ModelDefinitionAssets

const cadModulesBootstrapped = ephemeralBox("s.plugins.cad.modules.runtime.component.ts.cadModulesBootstrapped", false);

/** 🚀️ Loads model-definition assets and registers CAD computer modules from contributions once. */
export function bootstrapCadModules(contributionsJson?: string): void {
  if (cadModulesBootstrapped.current) return;
  registerModelDefinitionAssets(shippedModelDefinitionAssets());
  syncCadComputerContributions(contributionsJson ?? shippedCadComputerContributionsJson());
  cadModulesBootstrapped.current = true;
}

export { spatialShape, aecBuilding, aecBuildingEnergy, aecBuildingStructure };

