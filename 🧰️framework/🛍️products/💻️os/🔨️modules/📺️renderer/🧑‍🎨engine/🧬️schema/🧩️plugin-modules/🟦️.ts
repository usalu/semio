import type { PluginDependency } from "@semio-tech/framework-kernel/plugin-registry";
import { compileJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};


type DescriptorAuthorityV1 = Readonly<{pluginId:string;version:string;dependencies?:unknown}>;

const authority = compileJsonSchemaSubset({$ref:"#/$defs/descriptorAuthority"},schema);

/** 🪪️ Checks the descriptor owner and bounds its advertised package version. */
export function assertDescriptorIdentityV1(manifest:DescriptorAuthorityV1, owner:string):void {
  const {pluginId,version}=manifest;
  if(pluginId!==owner||authority.validate({pluginId,version}).length)
    throw Error("plugin-catalog-invalid: descriptor identity");
}

/** 🪢️ Admits exact, unique dependency edges under the catalog schema. */
export function admittedDescriptorDependenciesV1(manifest:DescriptorAuthorityV1):readonly PluginDependency[] {
  const issues=authority.validate(manifest);
  if(issues.some(issue=>/^\/dependencies\/\d+\/version /.test(issue)))
    throw Error("plugin-catalog-invalid: descriptor dependency version");
  if(issues.length) throw Error("plugin-catalog-invalid: descriptor dependencies");
  const edges=(manifest.dependencies??[]) as readonly PluginDependency[];
  if(new Set(edges.map(edge=>edge.pluginId)).size!==edges.length)
    throw Error("plugin-catalog-invalid: duplicate descriptor dependency identity");
  return edges;
}
