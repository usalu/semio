import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./quiet.json";
import schema from "../🧬️schema/🔣️.json";
import {scriptProcessQuietNoticeV1} from "../🟦️.ts";
test("quiet notice matches the bilingual fixture and SQLite substitution",()=>{
 const db=new Database(":memory:"),policy=schema.definitions.Policy.const;
 try{const row=db.query("SELECT replace(replace(replace(replace(replace(replace(:template, '{owner}', :owner), '{minutes}', :minutes), '{children}', :children), '{pids}', :pids), '{stallMinutes}', :stall), '{treeMinutes}', :tree) AS text");
 const expected=fixture.languages.map(language=>(row.get({":template":schema.definitions.Notice.const.quiet[language as "en"|"de"],":owner":fixture.owner,":minutes":String(Math.round(fixture.idleMilliseconds/60000)),":children":String(fixture.children.length),":pids":fixture.children.join(", "),":stall":String(Math.round(policy.stallMilliseconds/60000)),":tree":String(Math.round(policy.idleTreeMilliseconds/60000))}) as {text:string}).text).join("\n")+"\n";
 expect(expected).toBe(fixture.expected);expect(scriptProcessQuietNoticeV1(fixture.owner,fixture.idleMilliseconds,fixture.children,["en","de"])).toBe(expected);
 }finally{db.close();}
});
