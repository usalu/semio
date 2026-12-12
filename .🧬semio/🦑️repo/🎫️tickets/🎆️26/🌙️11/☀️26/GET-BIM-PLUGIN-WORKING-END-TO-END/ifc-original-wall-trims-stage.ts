import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="qi",outStage="qk"]=process.argv.slice(2);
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
const input=(name:string)=>readFileSync(join(import.meta.dir,name),"utf8");
const once=(text:string,before:string,after:string)=>{
 if(text.split(before).length!==2)throw Error("unexpected anchor: "+before.slice(0,100));
 return text.replace(before,after);
};
let j=current(joins);
const ringAt=j.indexOf("type RingKey"), buttAt=j.indexOf("fn butt_trim(",ringAt);
if(ringAt<0||buttAt<=ringAt)throw Error("join ring changed");
j=j.slice(0,ringAt)+input("ifc-original-trim-node.rs.in")+j.slice(buttAt);
j=once(j,"fn butt_trim(bands: &BTreeMap<String, Band>, id: &str, tip: Tip, through: &str, hit: Point, tangent: Vec2) -> Trim {\n    let (me, wall) = (&bands[id], &bands[through]);","pub(crate) fn butt_trim(me: &Band, wall: &Band, tip: Tip, hit: Point, tangent: Vec2) -> Trim {");
j=once(j,"    fn square(&self, tip: Tip) -> Trim {","    pub(crate) fn square(&self, tip: Tip) -> Trim {");
j=once(j,"                butt_trim(bands, id, tip, &through, hit, tangent)","                butt_trim(me, &bands[&through], tip, hit, tangent)");
const extensionAt=j.indexOf("/// ✂️ Where the faces of the through wall");
const nodeAt=j.indexOf("/// 🔗️ What one end does",extensionAt);
if(extensionAt<0||nodeAt<=extensionAt)throw Error("extension changed");
j=j.slice(0,extensionAt)+j.slice(nodeAt);
const leafAt="impl Trim {";
j=once(j,leafAt,`impl semio_framework_value::retirement::RetireOwned for Trim {
    type RetirementCursor = semio_framework_value::retirement::Leaf<Self>;
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::leaf(self) }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { std::mem::size_of::<Self>() }
}

`+leafAt);
const bandCursor=j.match(/impl semio_framework_value::retirement::RetireOwned for Band \{\n    type RetirementCursor = ([^;]+);/);
if(!bandCursor)throw Error("band retirement changed");
j=j.replace("semio_framework_value::retirement::Leaf<Self>;",bandCursor[1]+";");
const plan="    let me = (id.to_string(), tip);";
j=once(j,plan,`    let own = &bands[id];
    let mut trims = NodeTrim::new(id, own, tip);
    for (other, end) in members {
        trims.push(own, other.as_str(), &bands[other], *end);
    }
    let trim = trims.finish(own, |key| bands.get(key).copied()).unwrap_or_else(|| own.square(tip));
`+plan);
j=once(j,"    let limit = if all.iter().any(|end| prefers(end, EndJoin::Miter)) { f64::INFINITY } else { MITER_LIMIT };\n","");
j=once(j,"trim: node_trim(bands, id, tip, members, limit)","trim");
j=once(j,"        let tangent = bands[&through.0].axis.tangent_at(if through.1 == Tip::Start { 0.0 } else { 1.0 });\n        let trim = butt_trim(bands, id, tip, &through.0, bands[&through.0].tip(through.1), tangent);\n","");
j=once(j,"trim: node_trim(bands, id, tip, &ring, limit)","trim");
j=once(j,"    let trim = if ring.is_empty() { extension(bands, id, tip, &butting) } else { node_trim(bands, id, tip, &ring, limit) };\n","");
const anchor="/// 🧱️ The plan bands of the walls of one storey";
const m=once(current(main),anchor,input("ifc-original-wall-trims.rs.in")+anchor);
const testPath=rows.map(row=>row.path).find(path=>current(path).includes("let mut contacts = OriginalWallContacts::default();"));
if(!testPath)throw Error("issued House test changed");
const testAnchor="                assert_eq!(contacts.includes(&read, Tip::End, snapshot.walls.len(), Tip::Start), None);";
const tests=once(current(testPath),testAnchor,testAnchor+`
                use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::OriginalWallTrims;
                let mut trims = OriginalWallTrims::default();
                assert!(trims.get(&read, Tip::End).is_none());
                let mut done = false;
                for _ in 0..100_000 {
                    if caller.turn(grant, |cx| Ok(trims.step(&bands, &contacts, &read, cx))).expect("original wall trim turn").expect("funded original wall trim") {
                        done = true;
                        break;
                    }
                }
                assert!(done, "both issued wall trims publish");
                assert_eq!(trims.get(&read, Tip::Start), Some(warm.start));
                assert_eq!(trims.get(&read, Tip::End), Some(warm.end));
                assert_ne!(warm.start.left, warm.end.left);
                for _ in 0..(1 << 18) {
                    if trims.terminal_is_empty() { break; }
                    caller.retirement_turn(grant, |cx| Ok(trims.close_step(cx))).expect("wall trim close turn").expect("funded wall trim retirement");
                }
                assert!(trims.terminal_is_empty(), "trim rows and original source close");
                assert!(trims.get(&read, Tip::End).is_none());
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
