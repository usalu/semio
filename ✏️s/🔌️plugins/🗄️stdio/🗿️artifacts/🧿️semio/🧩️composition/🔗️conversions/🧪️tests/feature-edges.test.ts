import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import cases from "./feature-edges.json" with {type:"json"};
import {admitSemioConversionsV1,renderConversionDependenciesV1} from "../🟦️.ts";

test("conversion dependencies retain explicit optional feature edges",()=>{
 const db=new Database(":memory:"),targets=["dwg-a","dwg-b","png"];
 try{for(const row of cases){const rendered=renderConversionDependenciesV1({subset:"mesh",direction:"export",package:"example",manifest:"Cargo.toml",targets},"[features]\n"+Object.entries(row.features).map(([name,edges])=>`${name} = ${JSON.stringify(edges)}`).join("\n")),parsed=Bun.TOML.parse("[dependencies]\n"+rendered) as {dependencies:Record<string,{workspace:boolean;optional?:boolean}>};
  for(const name of targets){const oracle=db.query("select exists(select 1 from json_each(?1) f, json_each(f.value) e where e.value = ?2)").values(JSON.stringify(row.features),"dep:"+name)[0]![0];expect(Boolean(oracle),row.name+name).toBe(row.optional.includes(name));expect(parsed.dependencies[name]?.workspace).toBe(true);expect(parsed.dependencies[name]?.optional??false).toBe(Boolean(oracle));}
 }}finally{db.close();}
});


test("owned mesh manifests round-trip through the current renderer",()=>{
 const root=resolve(import.meta.dir,"../../.."),authority=admitSemioConversionsV1(JSON.parse(readFileSync(new URL("../🔣️.json",import.meta.url),"utf8"))),mesh=authority.conversions.filter(row=>row.subset==="mesh");expect(mesh).toHaveLength(2);
 for(const row of mesh){const text=readFileSync(resolve(root,row.manifest),"utf8"),manifest=Bun.TOML.parse(text) as {features:Record<string,string[]>},region=text.split("# 🧩️ Capability Dependencies\n")[1]?.split("# /🧩️ Capability Dependencies")[0];expect(region,row.package).toBe(renderConversionDependenciesV1(row,text)+"\n");expect(manifest.features.default).toContain("dwg");if(row.direction==="export")expect(manifest.features.default).toContain("png");}
});
