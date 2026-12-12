import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"qe"), out=join(gen,"qf"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("qe changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("qe postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/", editor=base+"✏️editor/🎮️commands/📤️export-model/🦀️.rs", test=base+"✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,120));return s.replace(a,b)};
let a=Buffer.from(images.get(editor)!).toString("utf8"),b=Buffer.from(images.get(test)!).toString("utf8");
const anchor=`    fn close_demand(&self, bytes: usize) -> Result<RetirementDemand, ValueError> {`;
const hook=`    /// 🧪️ Exposes only mounted IFC retirement state and original payload length to ownership tests.
    #[cfg(any(test, feature = "testkit"))]
    pub fn test_ifc_artifact_custody(&self) -> (bool, bool, Option<usize>) {
        (self.writer.is_some(), self.artifact.is_some(), self.artifact.as_ref().and_then(|owner| owner.original()).map(|artifact| artifact.bytes().len()))
    }

`;
a=once(a,anchor,hook+anchor);
const original=`        work.begin_close();
        for _ in 0..(1 << 18) {
            if work.terminal_is_empty() { break; }
            caller.retirement_turn(CLOSE_GRANT, |cx| work.close_step(cx)).expect("funded BCF writer and read retirement");
        }
        assert!(work.terminal_is_empty(), "BCF work and issued read must close");`;
const improved=`        let (_, artifact_retained, artifact_bytes) = work.test_ifc_artifact_custody();
        assert_eq!(artifact_retained, !cancel_during_writer, "only completed IFC emission owns an artifact");
        if !cancel_during_writer {
            assert!(artifact_bytes.is_some_and(|bytes| bytes > 0), "completed IFC bytes remain in custody before close");
        }
        let mut artifact_release_bytes = 0usize;
        let mut artifact_close_turns = 0usize;
        work.begin_close();
        for _ in 0..(1 << 18) {
            if work.terminal_is_empty() { break; }
            let (writer_active, artifact_active, _) = work.test_ifc_artifact_custody();
            let step = caller.retirement_turn(CLOSE_GRANT, |cx| work.close_step(cx)).expect("funded BCF writer and read retirement");
            if !writer_active && artifact_active {
                artifact_close_turns += 1;
                artifact_release_bytes = artifact_release_bytes.saturating_add(step.progress().released_bytes);
            }
        }
        assert!(work.terminal_is_empty(), "BCF work and issued read must close");
        if let Some(expected_bytes) = artifact_bytes {
            assert!(artifact_close_turns > 0, "the artifact had separately funded close turns");
            assert!(artifact_release_bytes >= expected_bytes, "artifact close paid at least the retained IFC payload bytes");
        } else {
            assert_eq!(artifact_close_turns, 0, "cancellation before completion has no artifact owner");
        }`;
b=once(b,original,improved);
const modified=new Map([[editor,a],[test,b]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
