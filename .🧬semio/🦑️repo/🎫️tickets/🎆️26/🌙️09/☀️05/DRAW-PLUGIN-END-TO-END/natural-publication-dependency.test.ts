import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve,dirname} from "node:path";
import fixture from "./natural-publication-dependency.json";

test("the picker resolves its actual document admission owner",async()=>{
 const manifestPath=resolve(fixture.manifest),ownerPath=resolve(fixture.owner),manifest=Bun.TOML.parse(await Bun.file(manifestPath).text()) as any,owner=Bun.TOML.parse(await Bun.file(ownerPath).text()) as any;
 const dependency=manifest.dependencies[fixture.package],source=await Bun.file(fixture.source).text(),ownerSource=await Bun.file(fixture.ownerSource).text();
 expect(source).toContain(fixture.reference);expect(ownerSource).toContain(fixture.declaration);
 expect(dependency?.path).toBeString();expect(resolve(dirname(manifestPath),dependency.path,"Cargo.toml")).toBe(ownerPath);expect(owner.package.name).toBe(fixture.package);
 const db=new Database(":memory:");try{expect(db.query("select json_extract(?1, '$.name')=json_extract(?2, '$.package') as matches").get(JSON.stringify(owner.package),JSON.stringify(fixture))).toEqual({matches:1});}finally{db.close();}
});
