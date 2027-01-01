import type { PluginDependency } from "@semio-tech/framework-kernel/plugin-registry";
import { validateJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};


type DescriptorAuthorityV1 = Readonly<{pluginId:string;version:string;dependencies?:unknown}>;

const authority = {$ref:"#/$defs/descriptorAuthority"} as const;

/** 🪪️ Checks the descriptor owner and bounds its advertised package version. */
export function assertDescriptorIdentityV1(manifest:DescriptorAuthorityV1, owner:string):void {
  const {pluginId,version}=manifest;
  if(pluginId!==owner||validateJsonSchemaSubset(authority,{pluginId,version},schema).length)
    throw Error("plugin-catalog-invalid: descriptor identity");
}

/** 🪢️ Admits exact, unique dependency edges under the catalog schema. */
export function admittedDescriptorDependenciesV1(manifest:DescriptorAuthorityV1):readonly PluginDependency[] {
  if(validateJsonSchemaSubset(authority,manifest,schema).length)
    throw Error("plugin-catalog-invalid: descriptor dependencies");
  const edges=(manifest.dependencies??[]) as readonly PluginDependency[];
  if(new Set(edges.map(edge=>edge.pluginId)).size!==edges.length)
    throw Error("plugin-catalog-invalid: duplicate descriptor dependency");
  return edges;
}
