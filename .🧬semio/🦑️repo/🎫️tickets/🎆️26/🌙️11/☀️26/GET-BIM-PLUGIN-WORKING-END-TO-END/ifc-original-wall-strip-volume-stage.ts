import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="rn",outStage="ro"]=process.argv.slice(2);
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
const attach=layout+"🧲️attach/🦀️.rs", attachTests=layout+"🧲️attach/🧪️tests/🔬️unit/🦀️.rs";
let source=current(attach), tests=current(attachTests);
const clip=source.indexOf("fn clip(polygon"), station=source.indexOf("/// 🧮️ How the arc length coordinate",clip);
if(clip<0||station<=clip)throw Error("strip volume helper anchor changed");
source=source.slice(0,clip)+readFileSync(join(import.meta.dir,"ifc-original-wall-strip-volume.rs.in"),"utf8")+source.slice(station);
source=once(source,"Some(k) if grid[k + 1] - grid[k] > 1e-12 => heights[k] + (heights[k + 1] - heights[k]) * (s - grid[k]) / (grid[k + 1] - grid[k]),\n        Some(k) => heights[k],","Some(k) => strip_height(s, grid[k], grid[k+1], heights[k], heights[k+1]),");
source=once(source,`        let (lower, upper) = (station.beyond(pair[0]), station.beyond(pair[1]));
        let strip = clip(&clip(&footprint, lower.0, lower.1), -upper.0, -upper.1);
        let (area, centroid) = area_centroid(&strip);
        if area > 0.0 {
            volume += area * interpolated(grid, heights, station.of(centroid).clamp(pair[0], pair[1]));
        }`,`        let mut strip = ClippedStrip::new(station.beyond(pair[0]), station.beyond(pair[1]));
        for (index, point) in footprint.iter().copied().enumerate() {
            strip.edge(point, footprint[(index+1)%footprint.len()]);
        }
        if let Some((area,center)) = strip.finish() {
            volume += area * interpolated(grid, heights, station.of(center).clamp(pair[0], pair[1]));
        }`);
tests=once(tests,"            let shape = WallShape { thickness: 0.3, length: 10.0, offset_left: 0.15, offset_right: 0.15, plan: None, has_joins: false };",`            use semio_framework_geometry::bulge::BulgeSeg;
            use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::{WallPlan, attach::OriginalWallVolume};
            let left = BulgeSeg::line(Point::new(0.0,0.15),Point::new(10.0,0.15));
            let right = BulgeSeg::line(Point::new(0.0,-0.15),Point::new(10.0,-0.15));
            let plan = WallPlan { left, right, outline: [(right.start,0.0),(right.end,0.0),(left.end,0.0),(left.start,0.0)], area: 3.0 };
            let shape = WallShape { thickness: 0.3, length: 10.0, offset_left: 0.15, offset_right: 0.15, plan: Some(plan), has_joins: false };`);
const originalTest="            assert!((summary.side_area-8.750005).abs()<1e-12);";
tests=once(tests,originalTest,originalTest+`
            let mut volume = OriginalWallVolume::new(&grid, &axis).expect("wall has a footprint");
            let mut actual=None;
            for _ in 0..10_000 {
                actual=caller.turn(grant, |cx| Ok(volume.step(cx))).expect("wall strip turn").expect("funded wall strip volume");
                if actual.is_some() { break; }
            }
            assert!((actual.expect("completed strip volume")-2.6250015).abs()<1e-12);
            drop(volume);`);
const changed=new Map([[attach,source],[attachTests,tests]]);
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
