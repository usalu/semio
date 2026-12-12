import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"qb"), out=join(gen,"qc"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("qb changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("qb postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/", editor=base+"✏️editor/🎮️commands/📤️export-model/🦀️.rs", test=base+"✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,120));return s.replace(a,b)};
let a=Buffer.from(images.get(editor)!).toString("utf8"),b=Buffer.from(images.get(test)!).toString("utf8");
a=once(a,`        if cx.is_cancelled() {
            return Err(Fault::from("bim.export.cancelled").into());
        }
        let format = payload.format.as_str();`,`        if cx.is_cancelled() {
            return Err(Fault::from("bim.export.cancelled").into());
        }
        if self.artifact.is_some() {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "completed IFC artifact must retire before another export turn").into());
        }
        let format = payload.format.as_str();`);
const needle=`        assert!(slot.borrow().is_none(), "work transferred the exact read");
        work.begin_close();`;
const replacement=`        assert!(slot.borrow().is_none(), "work transferred the exact read");
        if missing_selection {
            let retry = caller.turn(CLOSE_GRANT, |cx| {
                let input = ArtifactCommandInputs::<EditorApp<BimModelApp>> {
                    command: &command, snapshot: snapshot.as_ref(), snapshot_owner: Some(&snapshot),
                    snapshot_read: ArtifactCommandSnapshotRead { original: Some(&slot), operation: &operation, source: Some(semio_framework::action_bus::OriginalToolSourceBinding::borrow(cx)) },
                    config: &config, history: &history, interaction: &interaction, hover: &hover,
                    context: None, operation: &operation,
                };
                let before = cx.retained_progress();
                let result = work.step(&input, cx);
                assert_eq!(cx.retained_progress(), before, "retry must not allocate or publish");
                Ok(result)
            }).expect("funded retry inspection");
            let Err(error) = retry else { panic!("failed serialization must not resume the exhausted writer") };
            assert!(format!("{error:?}").contains("completed IFC artifact must retire"));
            assert!(!work.terminal_is_empty(), "failed artifact remains in funded close custody");
        }
        work.begin_close();`;
b=once(b,needle,replacement);
const modified=new Map([[editor,a],[test,b]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
