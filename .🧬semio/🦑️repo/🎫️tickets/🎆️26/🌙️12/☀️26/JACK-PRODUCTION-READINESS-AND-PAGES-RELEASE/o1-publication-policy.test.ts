import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./o1-publication-cases.json" with {type:"json"};
import {publicationSourceAllowedV1} from "./o1-publication-policy";
import {proveFinalRowsV1} from "./o1-final-proof";

test("the neutral source-admission cases match SQLite",()=>{
 const db=new Database(":memory:");try{const oracle=db.query("select case when ?1 is null then (?3 is null or ?2 is null) else (?1 is ?2 or ?1 is ?3 or ?1 is ?4) end as allowed");for(const row of cases){const result=publicationSourceAllowedV1(row.actual,row.base,row.final,row.predecessor);expect(result,row.id).toBe(row.allowed);expect(Boolean((oracle.get(row.actual,row.base,row.final,row.predecessor) as {allowed:number}).allowed),row.id).toBe(result)}}finally{db.close()}
});

test("the separate final proof rejects changed files and reappearing deletions",async()=>{
 const rows=[{path:"file",sha:"expected"}],view=new Map<string,string>([["file","expected"]]),read=async(path:string)=>view.get(path)??null;
 expect(await proveFinalRowsV1(rows,["deleted"],read)).toBe(2);
 view.set("file","changed");await expect(proveFinalRowsV1(rows,["deleted"],read)).rejects.toThrow();
 view.set("file","expected");view.set("deleted","returned");await expect(proveFinalRowsV1(rows,["deleted"],read)).rejects.toThrow();
});
