import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {admitPluginCatalogV1,pluginCatalogV1} from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🟦️.ts";
import {resolvePlaygroundBoot} from "../../../../../../🧰️framework/🔨️modules/🎠️kernel/🎮️playground-boot/🟦️.ts";
import {preparedXlsxBootCatalogV1} from "../../🧩️session-catalog/🟦️.ts";
import contribution from "../../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";

test("the XLSX browser boots only the verified prepared session",()=>{
 const raw=preparedXlsxBootCatalogV1(fixture.entries,fixture.playgrounds,fixture.session,fixture.session.variant,"http://localhost/"),now=performance.now(),rows=admitPluginCatalogV1(raw,{maxBytes:2097152,maxRows:512,maxEdges:4096,maxWork:65536,deadlineMs:now+30000,now:()=>performance.now(),cancelled:()=>false,progress:()=>{}}),boot=resolvePlaygroundBoot(pluginCatalogV1(rows),fixture.session.variant),db=new Database(":memory:");
 try { const oracle=db.query(`SELECT value FROM json_each(?1) ORDER BY key`).all(JSON.stringify(fixture.session.plugins.map(row=>row.pluginId))) as {value:string}[];
 expect(rows.targets.map(row=>row.pluginId)).toEqual(oracle.map(row=>row.value));
 expect(boot.plugins.map(row=>row.pluginId).sort()).toEqual(oracle.map(row=>row.value).sort());
 expect(boot.defaultAppId).toBe(fixture.session.defaultAppId);
 const projected=db.query(`SELECT json_object('variant',json_extract(?1,'$.variant'),'pluginId',json_extract(?1,'$.pluginId'),'aliases',json_extract(?1,'$.aliases'),'app',json_extract(?1,'$.app')) AS row`).get(JSON.stringify(fixture.playgrounds[0])) as {row:string};
 expect(raw.playgrounds).toEqual([JSON.parse(projected.row)]);
 expect(raw.playgrounds).toEqual([fixture.browserPlayground]);
 const wasm=db.query<{name:string},[string]>("SELECT replace(?1, '-', '_') || '.wasm' AS name").get(contribution.components.plugins[0]!.alternatePackage)!;
 expect(rows.targets.find(row=>row.pluginId==="stdio-office")?.wasmOut).toBe(wasm.name);
 expect(fixture.descriptorApps).toHaveLength(6);expect(fixture.descriptorApps).toContain(boot.defaultAppId!);
 expect(()=>preparedXlsxBootCatalogV1(fixture.entries,fixture.playgrounds,{...fixture.session,defaultAppId:"wrong"},fixture.session.variant,"http://localhost/")).toThrow();
 expect(()=>preparedXlsxBootCatalogV1(fixture.entries,fixture.playgrounds,{...fixture.session,plugins:fixture.session.plugins.map(row=>row.pluginId==="stdio-office"?{...row,activationEvents:["on-artifact-kind:s.stdio.docx"]}:row)},fixture.session.variant,"http://localhost/")).toThrow();
 } finally {db.close();}
});

test("a session without an optional program boots the editor without that dependency",()=>{
 const office=fixture.session.plugins.find(row=>row.pluginId==="stdio-office")!,session={...fixture.session,plugins:[{...office,dependencies:[]}]},raw=preparedXlsxBootCatalogV1(fixture.entries,fixture.playgrounds,session,session.variant,"http://localhost/"),now=performance.now();
 const boot=resolvePlaygroundBoot(pluginCatalogV1(admitPluginCatalogV1(raw,{maxBytes:2097152,maxRows:512,maxEdges:4096,maxWork:65536,deadlineMs:now+30000,now:()=>performance.now(),cancelled:()=>false,progress:()=>{}})),session.variant);
 expect(boot.plugins.map(row=>row.pluginId)).toEqual(["stdio-office"]);
 expect(boot.dependencyErrors).toEqual([]);
 expect(()=>preparedXlsxBootCatalogV1(fixture.entries,fixture.playgrounds,{...fixture.session,plugins:fixture.session.plugins.map(row=>({...row,dependencies:[]}))},fixture.session.variant,"http://localhost/")).toThrow();
});
