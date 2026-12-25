import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {parseVariantComponentSourceOwnerV1} from "../🟦️.ts";
import {readFileSync} from "node:fs";
const declaration=JSON.parse(readFileSync("✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🧬️schema/🔣️.json","utf8"));
test("prototype source admits only selected alternate component",()=>{const root=process.cwd(),component=declaration.components.plugins[0],path=resolve(root,component.manifest),owner=parseVariantComponentSourceOwnerV1(path,root,component);expect(owner.pluginId).toBe(component.pluginId);expect(owner.packageName).toBe(component.alternatePackage);expect(owner.wasmOut).toBe(component.outputName);expect(()=>parseVariantComponentSourceOwnerV1(path,root,{...component,componentPackageId:"semio:wrong"})).toThrow();expect(()=>parseVariantComponentSourceOwnerV1(path,root,{...component,manifest:"other/Cargo.toml"})).toThrow();expect(()=>parseVariantComponentSourceOwnerV1(path,root,{...component,productionPackage:component.alternatePackage})).toThrow();});
