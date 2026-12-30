import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,readFile,realpath} from "node:fs/promises";
import {changedSelectionV1} from "./full-editor-touch-policy";

type TouchSite=Readonly<{site:string;siteId:string;manifestSha256:string}>;
type TouchFixture=Readonly<{viewport:{width:number;height:number};editorName:string;query:string;resultColumn:string}>;

/** 📱️ Requires the full-editor touch witness to describe the exact accepted site and executed query. */
export async function readFullEditorTouchReportV1(path:string,expected:TouchSite):Promise<Buffer>{
 assert((await lstat(path)).isFile(),"Full-editor touch report is not a regular file");
 assert.equal(await realpath(path),path,"Full-editor touch report is not at its exact path");
 const [bytes,fixtureBytes]=await Promise.all([readFile(path),readFile(new URL("./full-editor-touch.json",import.meta.url))]);
 const report:unknown=JSON.parse(bytes.toString("utf8"));
 assert(report&&typeof report==="object"&&!Array.isArray(report),"Full-editor touch report missing");
 const row=report as Readonly<Record<string,unknown>>;
 const fixture=JSON.parse(fixtureBytes.toString("utf8")) as TouchFixture;
 assert.equal(row.schema,"semio.jack.full-editor-touch/v1");
 assert.equal(row.site,expected.site,"Full-editor touch site differs");
 assert.equal(row.siteId,expected.siteId,"Full-editor touch site ID differs");
 assert.equal(row.manifestSha256,expected.manifestSha256,"Full-editor touch manifest differs");
 assert.equal(row.fixtureSha256,createHash("sha256").update(fixtureBytes).digest("hex"),"Full-editor touch fixture differs");
 assert.equal(row.browser,"chromium");
 assert.deepEqual(row.viewport,fixture.viewport);
 assert.equal(row.emulatedTouch,true);
 assert.equal(row.renderer,"cpu-fallback");
 assert.equal(row.editorName,fixture.editorName);
 assert.equal(row.query,fixture.query);
 assert.equal(row.resultColumn,fixture.resultColumn);
 assert.equal(row.queryCompleted,true);
 assert(typeof row.resultCell==="string"&&row.resultCell.trim().length>0,"Touched result cell missing");
 assert(changedSelectionV1(row.initialSelection,row.selected),"Touch did not select a new graph entity");
 return bytes;
}
