import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️.json" with {type:"json"};
import definition from "../../📜️artifact-definition.json" with {type:"json"};
test("IDML mutation identities match the schema and deterministic executable contract",()=>{
 expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);const db=new Database(":memory:");try{const rows=(db.query("SELECT json_extract(value, \x27$.id\x27) AS id FROM json_each(?1, \x27$.mutations\x27) WHERE json_extract(value, \x27$.executable_registration\x27) = 1 ORDER BY id").all(JSON.stringify(definition)) as {id:string}[]).map(row=>row.id);expect(rows).toEqual([...fixture.mutations].sort());const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),declared=[...source.matchAll(/ArtifactExecutable::named\(\s*"([^"]+)"\s*\)/gu)].map(match=>match[1]).sort();expect(declared).toEqual(rows);expect(source).not.toContain("from_function_pointer");}finally{db.close();}
});
