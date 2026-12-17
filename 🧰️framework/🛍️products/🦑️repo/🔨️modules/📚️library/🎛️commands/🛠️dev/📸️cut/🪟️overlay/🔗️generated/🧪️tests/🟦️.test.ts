import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./🔣️.json" with {type:"json"};
import {generatedTypescriptLinkV1} from "../🟦️.ts";
test("only exact owner-derived generated outputs are removable",()=>{using db=new Database(":memory:");for(const row of rows){const oracle=db.query("select ?1 in (?2,?3) and ?4=?5 as ok").get(row.path,"✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/📦️packages/🟦️typescript/dist","✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/📦️packages/🟦️typescript/📤️dist/prototype",row.target,"/repo/.cache/b/p/m/a/ts/e6e47bd925ccef535dc6774fe84e3921/prototype/out") as {ok:number};expect(generatedTypescriptLinkV1("/repo","/repo/"+row.path,row.target,["/repo/.cache/b/p/m"])).toBe(row.accepted);expect(Boolean(oracle.ok)).toBe(row.accepted);}});
