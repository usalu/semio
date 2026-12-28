import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import fixture from "./🔣️matrix-defaults.json" with {type:"json"};
import schema from "../../🔣️.json" with {type:"json"};
test("PDF matrix defaults use the schema's bounded primitive array",()=>{
 const alias=readFileSync(new URL("../🔗️object-model/🦀️.rs",import.meta.url),"utf8"),db=new Database(":memory:");try{expect(alias).toMatch(/pub type PdfMatrix\s*=\s*\[f64;\s*6\]/);for(const row of fixture.rows){const source=readFileSync(new URL("../"+row.module+"/🦀️.rs",import.meta.url),"utf8"),pattern=new RegExp("#\\[value\\(default = \""+row.owner+"::identity\"\\)\\]\\s*pub matrix:\\s*\\["+fixture.element+";\\s*"+fixture.length+"\\]");expect(source).toMatch(pattern);const matrix=(schema.$defs as any)[row.owner].properties.matrix;expect((db.query("select json_extract(?1,'$.minItems')=?2 and json_extract(?1,'$.maxItems')=?2 and json_extract(?1,'$.type')='array' as ok").get(JSON.stringify(matrix),fixture.length) as {ok:number}).ok).toBe(1)}}finally{db.close()}
});
