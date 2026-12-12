import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"qg"), out=join(gen,"qh"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("qg changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("qg postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/", file=base+"🧬️schema/💡️inferences/🧱️wall-layout/🦀️.rs", test=base+"🧬️schema/💡️inferences/🧱️wall-layout/🧪️tests/🔬️unit/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,120));return s.replace(a,b)};
let a=Buffer.from(images.get(file)!).toString("utf8"),b=Buffer.from(images.get(test)!).toString("utf8");
a=once(a,`        if bands.ordinal != count || neighbourhood.collecting || neighbourhood.row != count {
            return Ok(false);
        }
        if self.source.is_none() {`,`        if bands.ordinal != count || neighbourhood.collecting || neighbourhood.row != count {
            return Ok(false);
        }
        if bands.values.get(target).is_none() || neighbourhood.neighbours.get(target).is_none() {
            return Err(ValueError::invariant("original wall contact parent row has retired").into());
        }
        if self.source.is_none() {`);
const fnStart=b.indexOf("async fn issued_original_wall_neighbourhood_matches_house_and_cancels() {"),fnEnd=b.indexOf("\n#[semio_framework_async_macros::async_test]",fnStart);
if(fnStart<0||fnEnd<0)throw Error("neighbourhood test boundaries");let t=b.slice(fnStart,fnEnd);
t=once(t,"    for cancel_during_build in [false, true] {","    for (cancel_during_build, cancel_contacts, retire_bands) in [(false, false, false), (false, false, true), (false, true, false), (true, false, false)] {");
const anchor=`            assert!(neighbours.includes(&read, snapshot.walls.len()).is_none(), "unpublished ordinal stays distinct");`;
const extra=`
            use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::{OriginalWallContacts, OriginalTipContact, JoinEnd, joins::{self, Tip}};
            let warm = joins::join(&storey_bands(snapshot.as_ref(), "st-ground"), "w-ground-south").expect("warm south wall");
            assert!(warm.joins.iter().any(|join| join.end == JoinEnd::End && join.other == "w-ground-east" && join.other_end == JoinEnd::Start), "warm south/east endpoint node");
            let east = snapshot.walls.iter().position(|(id, _)| id == "w-ground-east").expect("east wall");
            let basement = snapshot.walls.iter().position(|(id, _)| id == "w-basement-west").expect("basement wall");
            let mut contacts = OriginalWallContacts::default();
            assert!(contacts.contact(&read, Tip::End).is_none(), "unpublished contact is not ready");
            let mut contacts_done = false;
            let mut contacts_canceled = false;
            for turn in 0..100_000 {
                if cancel_contacts && turn == 12 { caller.cancel().cancel().await; }
                let result = caller.turn(grant, |cx| Ok(contacts.step(&bands, &neighbours, &read, cx))).expect("original contact turn");
                match result {
                    Ok(true) => { contacts_done = true; break; }
                    Ok(false) => {}
                    Err(semio_os_kernel::InferenceWorkFailure::Driver(semio_os_kernel::InferenceError::Cancelled)) if cancel_contacts && turn >= 12 => { contacts_canceled = true; break; }
                    Err(error) => panic!("issued House contacts refused: {error:?}"),
                }
            }
            assert_eq!((contacts_done, contacts_canceled), (!cancel_contacts, cancel_contacts));
            if contacts_done {
                assert_eq!(contacts.contact(&read, Tip::End), Some(OriginalTipContact::Node));
                assert_eq!(contacts.includes(&read, Tip::End, east, Tip::Start), Some(true), "issued contact agrees with warm south/east join");
                assert_eq!(contacts.includes(&read, Tip::End, basement, Tip::Start), Some(false), "coincident other-storey endpoint excluded");
                assert_eq!(contacts.contact(&read, Tip::Start), Some(OriginalTipContact::Free));
                assert_eq!(contacts.includes(&read, Tip::End, snapshot.walls.len(), Tip::Start), None);
            }
            for _ in 0..(1 << 18) {
                if contacts.terminal_is_empty() { break; }
                caller.retirement_turn(grant, |cx| Ok(contacts.close_step(cx))).expect("contact close turn").expect("funded contact retirement");
            }
            assert!(contacts.terminal_is_empty(), "contact rows and source close");
            if !cancel_contacts {
                if retire_bands {
                    for _ in 0..(1 << 18) {
                        if bands.get(&read, target).is_none() { break; }
                        caller.retirement_turn(grant, |cx| Ok(bands.close_step(cx))).expect("partial band close turn").expect("partial band retirement");
                    }
                    assert!(bands.get(&read, target).is_none());
                    assert!(!bands.terminal_is_empty(), "band source marker remains during row retirement");
                } else {
                    for _ in 0..(1 << 18) {
                        if neighbours.includes(&read, target).is_none() { break; }
                        caller.retirement_turn(grant, |cx| Ok(neighbours.close_step(cx))).expect("partial neighbourhood close turn").expect("partial neighbourhood retirement");
                    }
                    assert!(neighbours.includes(&read, target).is_none());
                    assert!(!neighbours.terminal_is_empty(), "neighbourhood source marker remains during row retirement");
                }
                let mut stale = OriginalWallContacts::default();
                let result = caller.turn(grant, |cx| {
                    let before = cx.retained_progress();
                    let result = stale.step(&bands, &neighbours, &read, cx);
                    assert_eq!(cx.retained_progress(), before, "retired parent refuses before retained work");
                    Ok(result)
                }).expect("stale parent inspection");
                assert!(result.is_err(), "contacts cannot start from a retired parent row");
                assert!(stale.terminal_is_empty(), "refusal did not admit contact ownership");
            }`;
t=once(t,anchor,anchor+extra);b=b.slice(0,fnStart)+t+b.slice(fnEnd);
const modified=new Map([[file,a],[test,b]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
