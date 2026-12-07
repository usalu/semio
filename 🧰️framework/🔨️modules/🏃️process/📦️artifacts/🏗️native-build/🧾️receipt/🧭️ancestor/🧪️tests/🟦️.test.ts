import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {dirname,join,resolve} from "node:path";
import {cargoProvenanceAncestorRootsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import rows from "./🔣️.json";

test("only registry source ancestors are omitted; cwd and selected manifest remain",()=>{const valid=new Ajv({strict:true}).compile(schema),db=new Database(":memory:"),root=resolve("/fixture"),cwd=join(root,"cut"),home=join(root,"live",".cache","cargo"),registry=join(home,"registry","src");try{for(const row of rows){expect(valid(row)).toBe(true);expect(db.query("SELECT ? != 'registry' AS kept").get(row.kind)).toEqual({kept:Number(row.kept)});const manifest=row.kind==="registry"?join(registry,"index","unicode-ident","Cargo.toml"):row.kind==="sibling"?join(home,"registry","src-other","crate","Cargo.toml"):join(cwd,"crate","Cargo.toml"),roots=cargoProvenanceAncestorRootsV1(cwd,[manifest],home);expect(roots.includes(cwd)).toBe(true);expect(roots.includes(dirname(manifest))).toBe(row.kept);}}finally{db.close();}});
