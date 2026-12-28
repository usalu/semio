import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {admitPluginCatalogV1,pluginCatalogV1} from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🟦️.ts";
import {resolvePlaygroundBoot} from "../../../../../../🧰️framework/🔨️modules/🎠️kernel/🎮️playground-boot/🟦️.ts";
import {preparedXlsxBootCatalogV1} from "../../../📕️stdio-xlsx/🧩️session-catalog/🟦️.ts";
import contribution from "../../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";

test("the glTF browser boots the verified prepared session with its owner and mesh programs",()=>{
 const raw=preparedXlsxBootCatalogV1(fixture.entries,fixture.playgrounds,fixture.session,fixture.session.variant,"http://localhost/"),now=performance.now(),rows=admitPluginCatalogV1(raw,{maxBytes:2097152,maxRows:512,maxEdges:4096,maxWork:65536,deadlineMs:now+30000,now:()=>performance.now(),cancelled:()=>false,progress:()=>{}}),boot=resolvePlaygroundBoot(pluginCatalogV1(rows),fixture.session.variant),db=new Database(":memory:");
 try { const oracle=db.query(`SELECT value FROM json_each(?1) ORDER BY key`).all(JSON.stringify(fixture.session.plugins.map(row=>row.pluginId))) as {value:string}[];
 expect(rows.targets.map(row=>row.pluginId)).toEqual(oracle.map(row=>row.value));
 expect(boot.plugins.map(row=>row.pluginId).sort()).toEqual(oracle.map(row=>row.value).sort());
 expect(boot.defaultAppId).toBe(fixture.session.defaultAppId);
 expect(boot.dependencyErrors).toEqual([]);
 expect(raw.playgrounds).toEqual([fixture.browserPlayground]);
 for(const plugin of contribution.components.plugins){const wasm=db.query<{name:string},[string]>("SELECT replace(?1, '-', '_') || '.wasm' AS name").get(plugin.alternatePackage)!;expect(rows.targets.find(row=>row.pluginId===plugin.pluginId)?.wasmOut).toBe(wasm.name);}
 expect(()=>preparedXlsxBootCatalogV1(fixture.entries,fixture.playgrounds,{...fixture.session,defaultAppId:"wrong"},fixture.session.variant,"http://localhost/")).toThrow();
 expect(()=>preparedXlsxBootCatalogV1(fixture.entries,fixture.playgrounds,{...fixture.session,plugins:fixture.session.plugins.map(row=>row.pluginId==="stdio-mesh"?{...row,activationEvents:["on-artifact-kind:s.stdio.obj"]}:row)},fixture.session.variant,"http://localhost/")).toThrow();
 } finally {db.close();}
});
