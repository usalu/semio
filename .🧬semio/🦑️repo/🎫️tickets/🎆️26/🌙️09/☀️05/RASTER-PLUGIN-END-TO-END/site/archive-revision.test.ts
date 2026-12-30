import {test, expect} from "bun:test";
import { ReservationSnapshotReads } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📖️snapshot-read/🎭️actor/🟦️.ts";
import fixture from "./archive-revision.json";
function make(revisions:string[], options:{foreign?:boolean;empty?:boolean;abort?:boolean}={}) {
 const actor=new ReservationSnapshotReads({session:{scope:{documentId:fixture.document}}} as any);let calls=0,live=true;
 (actor as any).command=async (create:any)=>{const cmd=create(1n);calls++;if("ReadDocumentIdentity" in cmd)return {DocumentIdentity:{identity:{app_instance_id:0,parent_document_id:options.empty?null:options.foreign?fixture.otherDocument:fixture.document,base_revision:BigInt(revisions.shift()!)}}}; if(options.abort)live=false;return {DocumentArchive:{archive:{id:"fixture"}}}};
 return {actor,current:()=>live,calls:()=>calls};
}
test("returns the exact checked native revision",async()=>{const t=make([fixture.revision,fixture.revision]);expect(await t.actor.readArchiveSnapshot(t.current)).toEqual({archive:{id:"fixture"},revision:BigInt(fixture.revision)});expect(t.calls()).toBe(3)});
test("refuses an edit between identity and archive completion",async()=>{const t=make([fixture.revision,fixture.changed]);await expect(t.actor.readArchiveSnapshot(t.current)).rejects.toThrow("document-archive.source-changed")});
test("refuses foreign or absent document ownership",async()=>{const t=make([fixture.revision],{foreign:true});await expect(t.actor.readArchiveSnapshot(t.current)).rejects.toThrow("document-archive.foreign-document");expect(t.calls()).toBe(1)});
test("abort after the archive command prevents revision publication",async()=>{const t=make([fixture.revision],{abort:true});await expect(t.actor.readArchiveSnapshot(t.current)).rejects.toThrow("document-archive.owner-retired")});

test("refuses null document identity",async()=>{const t=make([fixture.revision],{empty:true});await expect(t.actor.readArchiveSnapshot(t.current)).rejects.toThrow("document-archive.foreign-document");expect(t.calls()).toBe(1)});
