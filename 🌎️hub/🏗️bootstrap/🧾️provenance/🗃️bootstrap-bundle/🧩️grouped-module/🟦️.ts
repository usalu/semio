import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {validTrustedPluginModulePathV1} from "@semio-tech/plugin-registry/deployment/schema";
import {MODULE_BRIDGE_FILE,MODULE_VENDOR_DIRECTORY} from "@semio-tech/plugin-registry/deployment";
import {GUESTSLIM_FONT_RELATIVE,PLUGIN_HOST_SHIM_FILE} from "@semio-tech/framework-plugin/browser-bundle/materialization/contract";
import {utf8OrderV1} from "@semio-tech/framework/plugin-module";

export type GroupedPluginModuleFileV1=Readonly<{path:string;byteLength:number;sha256:string;blake3:string}>;
export type GroupedPluginModuleFactoryV1=Readonly<{component:string;package:string;apps:readonly string[];componentSha256:string;receiptSha256:string;sourcesSha256:string;transpileSha256:string;cores:readonly string[]}>;
export type GroupedPluginModuleV1=Readonly<{schema:"semio.hub.grouped-plugin-module/v1";pluginId:string;packageId:string;version:string;sourceCutDigest:string;descriptorSha256:string;defaultComponent:string;moduleDirectory:string;entry:string;factories:readonly GroupedPluginModuleFactoryV1[];files:readonly GroupedPluginModuleFileV1[]}>;
export type GroupedPluginModuleExpectedV1=Readonly<Pick<GroupedPluginModuleV1,"pluginId"|"packageId"|"version"|"sourceCutDigest"|"descriptorSha256"|"defaultComponent"|"factories">>;

/** 🧩️ Validates closed grouped module DATA against separately verified source and factory facts. */
export function readGroupedPluginModuleV1(value:unknown,expected:GroupedPluginModuleExpectedV1):GroupedPluginModuleV1{
 if(validateJsonSchemaSubset(schema,value).length)throw Error("Closed grouped plugin module required");
 const row=value as GroupedPluginModuleV1;
 if(row.pluginId!==expected.pluginId||row.packageId!==expected.packageId||row.version!==expected.version||row.sourceCutDigest!==expected.sourceCutDigest||row.descriptorSha256!==expected.descriptorSha256||row.defaultComponent!==expected.defaultComponent||row.packageId!=="semio:"+row.pluginId||!validTrustedPluginModulePathV1(row.moduleDirectory)||row.moduleDirectory.includes("/")||row.entry!==row.moduleDirectory+"/"+MODULE_BRIDGE_FILE)throw Error("Exact grouped plugin module identity required");
 const files=new Map<string,GroupedPluginModuleFileV1>(),folded=new Set<string>(),prefix=row.moduleDirectory+"/",vendor=MODULE_VENDOR_DIRECTORY+"/";
 for(const [index,file] of row.files.entries()){const fold=file.path.normalize("NFC").toLowerCase();if(!validTrustedPluginModulePathV1(file.path)||(!file.path.startsWith(prefix)&&!file.path.startsWith(vendor))||folded.has(fold)||index>0&&utf8OrderV1(row.files[index-1]!.path,file.path)>=0)throw Error("Distinct canonical ordered grouped module files required");folded.add(fold);files.set(file.path,file);}
 const file=(path:string,digest?:string)=>{const actual=files.get(path);if(!actual||digest!==undefined&&actual.sha256!==digest)throw Error("Exact grouped module asset required: "+path);};
 file(row.entry);file(prefix+PLUGIN_HOST_SHIM_FILE);file(prefix+"🔣️.json");file(prefix+"🛂️.descriptor.semio",row.descriptorSha256);file(GUESTSLIM_FONT_RELATIVE);
 if(row.factories.length!==expected.factories.length)throw Error("Exact grouped factory roster required");const components=new Set<string>(),packages=new Set<string>(),bases=new Set<string>(),apps=new Set<string>(),cores=new Set<string>();
 for(const [index,factory] of row.factories.entries()){
  const wanted=expected.factories[index];if(!wanted||factory.component!==wanted.component||factory.package!==wanted.package||JSON.stringify(factory.apps)!==JSON.stringify(wanted.apps)||factory.componentSha256!==wanted.componentSha256||factory.receiptSha256!==wanted.receiptSha256||factory.sourcesSha256!==wanted.sourcesSha256||factory.transpileSha256!==wanted.transpileSha256||JSON.stringify(factory.cores)!==JSON.stringify(wanted.cores))throw Error("Exact ordered grouped factory facts required");
  if(!/^[a-z0-9]+(?:[-_][a-z0-9]+)*$/u.test(factory.package)||!/^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(factory.component))throw Error("Canonical grouped factory identity required");const base=factory.package.replaceAll("-","_");if(components.has(factory.component)||packages.has(factory.package)||bases.has(base))throw Error("Distinct grouped factories required");components.add(factory.component);packages.add(factory.package);bases.add(base);
  for(const app of factory.apps){if(apps.has(app))throw Error("Disjoint grouped factory apps required");apps.add(app);}
  file(prefix+base+".js");file(prefix+base+".component.json",factory.receiptSha256);file(prefix+base+".sources.json",factory.sourcesSha256);file(prefix+base+".transpile.json",factory.transpileSha256);
  for(const core of factory.cores){if(!core.startsWith(prefix+base+".core")||!core.endsWith(".wasm")||cores.has(core))throw Error("Exact grouped factory core required");file(core);cores.add(core);}
 }
 if(!components.has(row.defaultComponent))throw Error("Declared grouped default component required");for(const path of files.keys())if(path.startsWith(prefix)&&/\.core[^/]*\.wasm$/u.test(path)&&!cores.has(path))throw Error("Undeclared grouped factory core");
 return Object.freeze({...row,factories:Object.freeze(row.factories.map(factory=>Object.freeze({...factory,apps:Object.freeze([...factory.apps]),cores:Object.freeze([...factory.cores])}))),files:Object.freeze(row.files.map(file=>Object.freeze({...file})))});
}

/** 🧾️ Encodes the admitted grouped module in the fixed portable catalog order. */
export function encodeGroupedPluginModuleV1(value:unknown,expected:GroupedPluginModuleExpectedV1):Uint8Array{const r=readGroupedPluginModuleV1(value,expected);return new TextEncoder().encode(JSON.stringify({schema:r.schema,pluginId:r.pluginId,packageId:r.packageId,version:r.version,sourceCutDigest:r.sourceCutDigest,descriptorSha256:r.descriptorSha256,defaultComponent:r.defaultComponent,moduleDirectory:r.moduleDirectory,entry:r.entry,factories:r.factories.map(f=>({component:f.component,package:f.package,apps:f.apps,componentSha256:f.componentSha256,receiptSha256:f.receiptSha256,sourcesSha256:f.sourcesSha256,transpileSha256:f.transpileSha256,cores:f.cores})),files:r.files.map(f=>({path:f.path,byteLength:f.byteLength,sha256:f.sha256,blake3:f.blake3}))})+"\n");}
