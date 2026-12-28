import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {parseVariantComponentSourceOwnerV1} from "../🟦️.ts";
import {readFileSync} from "node:fs";
const components=["📕️stdio-xlsx","🧊️stdio-gltf"].flatMap(variant=>JSON.parse(readFileSync(`✏️s/🧑‍💻dev/🎭️variants/${variant}/🧬️schema/🔣️.json`,"utf8")).components.plugins);
for(const component of components)test(`prototype source admits only the selected alternate component ${component.alternatePackage}`,()=>{const root=process.cwd(),path=resolve(root,component.manifest),owner=parseVariantComponentSourceOwnerV1(path,root,component);expect(owner.pluginId).toBe(component.pluginId);expect(owner.packageName).toBe(component.alternatePackage);expect(owner.wasmOut).toBe(component.outputName);expect(()=>parseVariantComponentSourceOwnerV1(path,root,{...component,componentPackageId:"semio:wrong"})).toThrow();expect(()=>parseVariantComponentSourceOwnerV1(path,root,{...component,manifest:"other/Cargo.toml"})).toThrow();expect(()=>parseVariantComponentSourceOwnerV1(path,root,{...component,productionPackage:component.alternatePackage})).toThrow();});
