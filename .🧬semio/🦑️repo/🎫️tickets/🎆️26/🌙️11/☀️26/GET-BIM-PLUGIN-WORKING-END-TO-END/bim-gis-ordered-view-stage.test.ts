import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {applyPatch,parsePatch} from "diff";
import {Database} from "bun:sqlite";
import {prepareWorkerOrderedTransportV1} from "./bim-worker-view-order-stage.ts";
const g=join(import.meta.dirname,"\u{1f5d1}\uFE0Fgenerated"),stage=join(g,"bim-gis-ordered-view-stage"),sha=(b:Uint8Array|string)=>Bun.SHA256.hash(b,"hex");
test("frozen GIS fixture carries revisions and tests late expiry under the staged Worker",async()=>{
 const descBytes=await readFile(join(stage,"patch-stage.json")),d=JSON.parse(descBytes.toString()),patch=await readFile(join(stage,"input.patch"),"utf8"),source=JSON.parse(await readFile(join(g,"bim-candidate-source-1625.json"),"utf8")),sections=parsePatch(patch);expect(d.baseReviewSha256).toBe("06776a145f4f1e88c29806ead102f4a5f954554510b58010bd0958666a600d2a");expect(sha(patch)).toBe(d.patchSha256);expect(sections.length).toBe(2);
 const outputs=await Promise.all(d.files.map(async(row:any,i:number)=>{const before=await readFile(join(source.root,row.path),"utf8");expect(sha(before)).toBe(row.pre);const after=applyPatch(before,sections[i]!,{fuzzFactor:0});expect(typeof after).toBe("string");expect(sha(after as string)).toBe(row.post);expect(()=>new Bun.Transpiler({loader:"ts"}).transformSync(after as string)).not.toThrow();return after as string}));
 expect(outputs[0]).toContain("viewRevision: \"1\"");expect(outputs[1]).toContain("viewRevision: \"2\"");expect(outputs[1]).toContain("expect(state.browserActorViewRevision).toBe(\"2\")");
 const staged=await prepareWorkerOrderedTransportV1(),worker=staged.files.find(f=>f.path.endsWith("\u{1f477}\uFE0Fworker/\u{1f7e6}\uFE0F.ts"))!.source,start=worker.indexOf("case \"browser-actor-view-state\":"),end=worker.indexOf("case \"browser-actor-ui-patch-result\":",start);expect(start).toBeGreaterThan(-1);expect(end).toBeGreaterThan(start);
 const state={openClientInstanceId:"same",closed:false,docAbort:new AbortController(),browserActorViewState:null as any,browserActorViewRevision:null as string|null,browserActorReservation:{refreshHostView(){}}};const receive=new Function("parseBrowserActorViewStateRequest","artifactState","return request => { switch(request.kind) {"+worker.slice(start,end)+"} }")((x:any)=>x,()=>state);
 using db=new Database(":memory:");for(const [revision,locale] of [["1","de"],["2","en"],["1","de"]]){const before=state.browserActorViewRevision,expected=(db.query("select ?1 is null or cast(?2 as integer)>cast(?1 as integer) as accept").get(before,revision) as {accept:number}).accept;receive({kind:"browser-actor-view-state",clientInstanceId:"same",scope:{spaceId:"s",documentId:"d"},viewRevision:revision,viewState:{locale}});if(expected)expect(state.browserActorViewState.locale).toBe(locale);else expect(state.browserActorViewRevision).toBe(before)}expect(state.browserActorViewState.locale).toBe("en");
});
