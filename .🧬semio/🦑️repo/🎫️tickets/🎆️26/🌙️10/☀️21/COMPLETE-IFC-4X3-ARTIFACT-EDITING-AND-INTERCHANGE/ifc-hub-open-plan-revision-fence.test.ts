/** 🛡️ Keeps the production open-plan descriptor and checkpoint within one directory revision. */
import {expect,test} from "bun:test";

test("the open-plan owner fences the descriptor and active checkpoint with the same revision",async()=>{
 const source=await Bun.file("🌎️hub/🏗️bootstrap/🔑️access-grants/🦀️.rs").text();
 const start=source.indexOf("pub async fn issue_document_open_plan_inner(");
 const end=source.indexOf("\npub async fn issue_document_open_plan(",start+1);
 expect(start).toBeGreaterThanOrEqual(0);
 expect(end).toBeGreaterThan(start);
 const body=source.slice(start,end);
 const capture=body.indexOf("let directory_revision = state.directory.head_seq()");
 const descriptor=body.indexOf("state.directory.get_document_descriptor(&scope)");
 const checkpoint=body.indexOf(".get_active_artifact_checkpoint(&scope)");
 const validated=body.indexOf("authority.validate()");
 const recheck=body.indexOf(" != directory_revision {");
 const issue=body.indexOf("state.document_open_plans.issue(");
 const boundaries=[capture,descriptor,checkpoint,validated,recheck,issue];
 expect(boundaries.every(index=>index>=0)).toBe(true);
 expect(boundaries).toEqual(boundaries.toSorted((a,b)=>a-b));
 expect(body).toContain("document_open_revalidation(&state, &scope, &subject, directory_revision).await?;");
});
