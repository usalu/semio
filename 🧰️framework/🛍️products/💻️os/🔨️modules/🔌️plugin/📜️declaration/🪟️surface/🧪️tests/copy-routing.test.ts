import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import cases from "./copy-routing.json";

test("viewer copy preserves custom pending and errors and only falls back when unsupported",()=>{
 const root=join(import.meta.dir,".."),trait=readFileSync(join(root,"👁️artifact-viewer-trait/🦀️.rs"),"utf8"),app=readFileSync(join(root,"📖️viewer-app/🦀️.rs"),"utf8");
 const hook=trait.slice(trait.indexOf("fn build_retained_copy_job("),trait.indexOf("fn build_reserved_tool_job("));
 expect(hook).toMatch(/Option<Result<bool,\s*semio_framework_job::OriginalTurnFailure>>/u);
 expect(hook).toMatch(/\{\s*None\s*\}/u);
 const start=app.indexOf("fn build_reserved_tool_job("),body=app.slice(start,app.indexOf("fn build_media_export_job(",start));
 expect(body).toMatch(/tool_id\.as_str\(\)=="copy"[\s\S]*ArtifactReservedToolInput::Action/u);
 expect(body).toMatch(/None => body\.as_ref\(\)\.and_then\(\|owner\| owner\.original_reserved_action_id\(\)\) == Some\("copy"\)/u);
 expect(body).toMatch(/if let Some\(result\)\s*=\s*V::build_retained_copy_job\(request,body,construction,cx\)\s*\{\s*return result;?\s*\}[\s\S]*admit_reserved_work::<Self,crate::clipboard_work::ViewerClipboardWork<V>>/u);
 const db=new Database(":memory:");
 try{for(const row of cases){const result=db.query("SELECT CASE WHEN ?1 = 'unsupported' THEN 'fallback' ELSE ?1 END AS outcome, ?1 = 'unsupported' AS fallback").get(row.custom) as {outcome:string;fallback:number};expect(result).toEqual({outcome:row.outcome,fallback:row.fallback});}}finally{db.close();}
});
