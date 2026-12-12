import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="zx",outStage="qy"]=process.argv.slice(2);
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
const j=once(current(joins),"fn overlap_area(a: &Band, b: &Band) -> f64 {",readFileSync(join(import.meta.dir,"ifc-original-band-overlap.rs.in"),"utf8")+"fn overlap_area(a: &Band, b: &Band) -> f64 {");
let m=current(main);
const start=m.indexOf("pub struct WallAlongContacts");
const end=m.indexOf("/// 🧭️ A join from one trimmed endpoint",start);
if(start<0||end<=start)throw Error("along-wall context changed");
let along=m.slice(start,end);
along=once(along,"    pub crossings: [Option<Point>; 2],","    pub crossings: [Option<Point>; 2],\n    pub overlap_area: f64,");
along=once(along,"    pending: Option<WallAlongContacts>,","    pending: Option<WallAlongContacts>,\n    overlap: Option<joins::OriginalBandOverlap>,\n    overlap_done: bool,");
along=once(along,"                self.pair = WallAlongContacts::default();","                self.pair = WallAlongContacts::default();\n                self.overlap_done = false;");
along=once(along,"        if !cx.charge_work_unit() {",`        if let Some(overlap) = self.overlap.as_mut() {
            if !self.overlap_done {
                if let Some(area) = overlap.step(cx)? {
                    self.pair.overlap_area = area;
                    self.overlap_done = true;
                }
            } else if overlap.close_step(cx)? {
                self.overlap = None;
                self.pending = Some(self.pair);
            }
            return Ok(false);
        }
        if !cx.charge_work_unit() {`);
along=once(along,`            for (slot, point) in self.pair.crossings.iter_mut().zip(joins::crossings(&own, &other)) {
                *slot = Some(point);
            }
            self.pending = Some(self.pair);`,`            for (slot, point) in self.pair.crossings.iter_mut().zip(joins::crossings(&own, &other)) {
                *slot = Some(point);
            }
            if self.pair.crossings[0].is_some() {
                self.overlap = joins::OriginalBandOverlap::new(&own, &other);
            }
            if self.overlap.is_none() {
                self.pending = Some(self.pair);
            }`);
along=once(along,"        if self.values.terminal_is_empty() { Ok(Default::default()) } else { self.values.retirement_demands(body) }",`        if let Some(overlap) = self.overlap.as_ref() {
            return overlap.retirement_demands(body);
        }
        if self.values.terminal_is_empty() { Ok(Default::default()) } else { self.values.retirement_demands(body) }`);
along=once(along,"        if !self.values.terminal_is_empty() && !self.values.close_step(cx)? {",`        if let Some(overlap) = self.overlap.as_mut() {
            if !overlap.close_step(cx)? {
                return Ok(false);
            }
            self.overlap = None;
        }
        if !self.values.terminal_is_empty() && !self.values.close_step(cx)? {`);
along=once(along,"self.source.is_none() && self.values.terminal_is_empty()","self.source.is_none() && self.values.terminal_is_empty() && self.overlap.is_none()");
m=m.slice(0,start)+along+m.slice(end);
const testPath=rows.map(row=>row.path).find(path=>current(path).includes("published crossing row"));
if(!testPath)throw Error("issued House test changed");
const tests=once(current(testPath),`                assert!(warm.joins.iter().any(|join| join.kind == JoinKind::Cross && join.other == "w-ground-crossing"));
                assert_eq!(along.get(&read, crossing).expect("published crossing row").crossings, [Some(Point::new(2.0, 0.0)), None]);`,`                let warm_crossing = warm.joins.iter().find(|join| join.kind == JoinKind::Cross && join.other == "w-ground-crossing").expect("warm crossing");
                let issued_crossing = along.get(&read, crossing).expect("published crossing row");
                assert_eq!(issued_crossing.crossings, [Some(Point::new(2.0, 0.0)), None]);
                assert_eq!(issued_crossing.overlap_area.to_bits(), warm_crossing.overlap_area.to_bits());
                assert!((issued_crossing.overlap_area - 0.09).abs() < 1e-12);`);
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
