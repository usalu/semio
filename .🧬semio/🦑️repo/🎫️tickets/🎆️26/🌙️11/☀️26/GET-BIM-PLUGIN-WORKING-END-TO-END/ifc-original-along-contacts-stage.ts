import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="qq",outStage="qs"]=process.argv.slice(2);
if(!/^[a-z0-9]{2}$/.test(baseStage)||!/^[a-z0-9]{2}$/.test(outStage))throw Error("stage name changed");
const from=join(gen,baseStage), out=join(gen,outStage);
if(existsSync(out))throw Error("candidate already exists");
const sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
type Row={path:string;pre:string;post:string};
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8"));
const patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("upstream patch changed");
const rows:Row[]=desc.files;
const before=new Map<string,Uint8Array>(rows.map(row=>{
 const data=readFileSync(resolve(root,row.path));
 if(sha(data)!==row.pre)throw Error("preimage changed: "+row.path);
 return [row.path,data];
}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const upstream=applyToolingPatchImagesV1(before,patch);
for(const row of rows)if(sha(upstream.get(row.path)!)!==row.post)throw Error("upstream image changed: "+row.path);
const layout="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/";
const main=layout+"🦀️.rs", joins=layout+"🔗️joins/🦀️.rs";
const current=(path:string)=>Buffer.from(upstream.get(path)!).toString("utf8");
const once=(text:string,before:string,after:string)=>{
 if(text.split(before).length!==2)throw Error("unexpected anchor: "+before.slice(0,100));
 return text.replace(before,after);
};
const anchor="/// 🧭️ A join from one trimmed endpoint";
const m=once(current(main),anchor,readFileSync(join(import.meta.dir,"ifc-original-along-contacts.rs.in"),"utf8")+anchor);
const j=once(current(joins),"fn crossings<'a>(","pub(crate) fn crossings<'a>(");
const testPath=rows.map(row=>row.path).find(path=>current(path).includes("both issued wall trims publish"));
if(!testPath)throw Error("issued House test changed");
let tests=current(testPath);
tests=once(tests,`    for (cancel_during_build, cancel_contacts, retire_bands) in [(false, false, false), (false, false, true), (false, true, false), (true, false, false)] {
        let snapshot = Arc::new(house());`,`    for (cancel_during_build, cancel_contacts, retire_bands) in [(false, false, false), (false, false, true), (false, true, false), (true, false, false)] {
        let mut house_with_spur = house();
        let mut spur = house_with_spur.walls["w-ground-south"].clone();
        spur.axis = Axis::Line { start: Point2 { x: 4.0, y: 0.0 }, end: Point2 { x: 4.0, y: 2.0 } };
        house_with_spur.walls.insert("w-ground-spur".into(), spur);
        let mut crossing = house_with_spur.walls["w-ground-south"].clone();
        crossing.axis = Axis::Line { start: Point2 { x: 2.0, y: -2.0 }, end: Point2 { x: 2.0, y: 2.0 } };
        house_with_spur.walls.insert("w-ground-crossing".into(), crossing);
        let snapshot = Arc::new(house_with_spur);`);
const checkpoint="                assert!(trims.plan(&read).is_none());\n                assert!(trims.get(&read, Tip::End).is_none());";
tests=once(tests,checkpoint,checkpoint+`
                use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::{JoinKind, OriginalWallAlongContacts};
                let mut along = OriginalWallAlongContacts::default();
                let mut along_done = false;
                for _ in 0..100_000 {
                    if caller.turn(grant, |cx| Ok(along.step(&bands, &neighbours, &read, cx))).expect("original along-wall contact turn").expect("funded along-wall contact") {
                        along_done = true;
                        break;
                    }
                }
                assert!(along_done);
                let spur = snapshot.walls.iter().position(|(id, _)| id == "w-ground-spur").expect("edited spur");
                let crossing = snapshot.walls.iter().position(|(id, _)| id == "w-ground-crossing").expect("edited crossing");
                assert!(warm.joins.iter().any(|join| join.kind == JoinKind::Through && join.other == "w-ground-spur" && join.other_end == JoinEnd::Start));
                let spur_contact = along.get(&read, spur).expect("published spur row");
                assert_eq!(spur_contact.through, [Some(Point::new(4.0, 0.0)), None]);
                assert_eq!(spur_contact.crossings, [None, None]);
                assert!(warm.joins.iter().any(|join| join.kind == JoinKind::Cross && join.other == "w-ground-crossing"));
                assert_eq!(along.get(&read, crossing).expect("published crossing row").crossings, [Some(Point::new(2.0, 0.0)), None]);
                assert_eq!(along.get(&read, basement), Some(Default::default()));
                for _ in 0..(1 << 18) {
                    if along.terminal_is_empty() { break; }
                    caller.retirement_turn(grant, |cx| Ok(along.close_step(cx))).expect("along-wall close turn").expect("funded along-wall retirement");
                }
                assert!(along.terminal_is_empty());
                assert!(along.get(&read, spur).is_none());
`);
const changed=new Map([[main,m],[joins,j],[testPath,tests]]);
function section(path:string,old:string,output:string):string {
 if(!old.endsWith("\n")||!output.endsWith("\n"))throw Error("line ending changed");
 const a=old.slice(0,-1).split("\n"), b=output.slice(0,-1).split("\n");
 const header=["diff --git a/"+path+" b/"+path,"--- a/"+path,"+++ b/"+path,"@@ -1,"+a.length+" +1,"+b.length+" @@"].join("\n")+"\n";
 return header+a.map(line=>"-"+line+"\n").join("")+b.map(line=>"+"+line+"\n").join("");
}
const retained=patch.split(/(?=^diff --git )/mu).filter(part=>![...changed.keys()].some(path=>part.startsWith("diff --git a/"+path+" b/"+path+"\n"))).join("");
const nextPatch=retained+[...changed].map(([path,data])=>section(path,Buffer.from(before.get(path)!).toString("utf8"),data)).join("");
const verified=applyToolingPatchImagesV1(before,nextPatch);
const files=rows.map(row=>{
 const post=sha(verified.get(row.path)!);
 if(post!==(changed.has(row.path)?sha(changed.get(row.path)!):row.post))throw Error("unrelated image changed: "+row.path);
 return {...row,post};
});
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed: "+input.path);
mkdirSync(out);
writeFileSync(join(out,"input.patch"),nextPatch);
writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(nextPatch),files},null,2)+"\n");
console.log(JSON.stringify({files:files.length,patchSha256:sha(nextPatch),inputs:desc.inputs?.length??0}));
