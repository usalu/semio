import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {parsePrototypeComponentSourceOwnerV1} from "../🟦️.ts";
import {readFileSync} from "node:fs";
const declaration=JSON.parse(readFileSync("✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🧬️schema/🔣️.json","utf8"));
test("prototype source admits only selected alternate component",()=>{const root=process.cwd(),component=declaration.prototypeComponent,path=resolve(root,component.manifest),owner=parsePrototypeComponentSourceOwnerV1(path,root,component);expect(owner.pluginId).toBe(component.pluginId);expect(owner.packageName).toBe(component.alternatePackage);expect(owner.wasmOut).toBe(component.outputName);expect(()=>parsePrototypeComponentSourceOwnerV1(path,root,{...component,componentPackageId:"semio:wrong"})).toThrow();expect(()=>parsePrototypeComponentSourceOwnerV1(path,root,{...component,manifest:"other/Cargo.toml"})).toThrow();expect(()=>parsePrototypeComponentSourceOwnerV1(path,root,{...component,productionPackage:component.alternatePackage})).toThrow();});
