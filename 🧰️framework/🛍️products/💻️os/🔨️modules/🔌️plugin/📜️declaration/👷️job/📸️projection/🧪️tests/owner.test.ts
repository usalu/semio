import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import Ajv from "ajv";
import owner from "./owner.json" with {type:"json"};
import schema from "./owner.schema.json" with {type:"json"};

test("projection imports its declared canonical job owner",()=>{
 expect(new Ajv({strict:true}).validate(schema,owner)).toBe(true);
 const root=resolve(import.meta.dir,".."),manifest=join(root,"📦️packages/🦀️rust/Cargo.toml"),doc=Bun.TOML.parse(readFileSync(manifest,"utf8")) as {lib:{path:string};dependencies:Record<string,{path:string}>},dependency=doc.dependencies[owner.crate];
 expect(dependency.path).toBe(owner.manifest);
 expect(doc.lib.path).toBe("../../root.rs");
 const source=readFileSync(join(root,"🦀️.rs"),"utf8"),standalone=readFileSync(join(root,"root.rs"),"utf8"),ownerRoot=readFileSync(resolve(manifest,"..",owner.manifest,"../../🦀️.rs"),"utf8"),declaration=readFileSync(resolve(manifest,"..",owner.manifest,"../../📦️producer/🦀️.rs"),"utf8"),db=new Database(":memory:");
 try{const sql=db.query("SELECT instr(?1,?2)>0 AND instr(?3,?4)>0 AND instr(?3,'mod projection;')=0 AND instr(?5,'pub use producer::{ArtifactReservedJob,')>0 AND instr(?5,'pub mod projection;')>0 AND instr(?6,?7)>0 AS valid").get(source,`use crate::${owner.trait};`,standalone,`pub use ${owner.module}::projection::*;`,ownerRoot,declaration,`pub trait ${owner.trait}`) as {valid:number};expect(Boolean(sql.valid)).toBe(true);}finally{db.close();}
});
