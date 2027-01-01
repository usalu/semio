/** 🚦 Converges a qualified source cut and Pages journal under the publisher's owner fence. */
import assert from "node:assert/strict";
import {inspectIfcSourceJournal,resumeIfcSourceJournal} from "./ifc-source-stage-journal.ts";
import {resumePagesJournal} from "./ifc-pages-stage-journal.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

type Release={
 source:Parameters<typeof resumeIfcSourceJournal>[0];
 pages:Parameters<typeof resumePagesJournal>[0];
 nextPin:string;
 verify:()=>Promise<void>;
 rebuild:()=>Promise<string>;
 checkPhysical:()=>Promise<void>;
 onPagesStep?:Parameters<typeof resumePagesJournal>[2];
};

/** 📦 Publishes only after the installed ordinary source reproduces the qualified package. */
export async function publishIfcPreparedRelease(release:Release){
 const {source,pages,nextPin,verify,rebuild,checkPhysical,onPagesStep}=release;
 const complete=async()=>{
  assert.ok((await inspectIfcSourceJournal(source)).every(row=>row.live===row.entry.after&&!row.pending));
 };
 await verify();
 await resumeIfcSourceJournal(source,verify);
 await verify();
 await complete();
 assert.equal(await rebuild(),nextPin,"Ordinary source did not reproduce the authenticated release");
 await verify();
 await complete();
 const result=await resumePagesJournal(pages,nextPin,async step=>{
  await verify();await complete();await onPagesStep?.(step);
 });
 await verify();
 await complete();
 await readPinnedStandaloneIfcSite(pages.checkout,nextPin);
 await checkPhysical();
 await readPinnedStandaloneIfcSite(pages.checkout,nextPin);
 await verify();
 return result;
}
