import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { join } from "node:path";
import Ajv from "ajv";
import fixture from "./🧫️fixtures/cad-path-bound.json" with { type:"json" };
import instance from "../🧬️schema/🔣️.json" with { type:"json" };
import products from "../../📂️paths/🧬️schema/🔣️.json" with { type:"json" };

test("authored source-cut Structure paths fit the inventory limit",()=>{
 const schema={type:"object",required:["workspace","owner","variant","digest","component","file","maximum"],additionalProperties:false,properties:{workspace:{type:"string"},owner:{type:"string"},variant:{type:"string"},digest:{type:"string",pattern:"^[a-f0-9]{64}$"},component:{type:"string"},file:{type:"string"},maximum:{const:256}}};
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const p=instance.definitions.Policy.const, base=join(fixture.workspace,".cache/b/p/m/c",fixture.digest,products.definitions.Protocol.const.directory,"prototype",p.directory,"0".repeat(p.ownerKeyLength),fixture.variant);
 const db=new Database(":memory:"); db.run("PRAGMA encoding = \"UTF-16le\"");
 for(const [part,length] of [[p.modules,250],[p.extensions,253]] as const){const path=join(base,part,fixture.component,fixture.file);const row=db.query("select length(cast(? as blob))/2 as n").get(path) as {n:number};expect(row.n).toBe(length);expect(row.n).toBeLessThanOrEqual(fixture.maximum);expect(path.length).toBe(row.n);const former=path.replace("/"+p.directory+"/","/instances/");const before=db.query("select length(cast(? as blob))/2 as n").get(former) as {n:number};expect(before.n).toBe(length+8);expect(before.n).toBeGreaterThan(fixture.maximum);}
 db.close();
});
