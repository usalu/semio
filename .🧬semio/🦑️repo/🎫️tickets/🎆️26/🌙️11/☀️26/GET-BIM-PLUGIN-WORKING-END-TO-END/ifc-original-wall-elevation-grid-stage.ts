import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="rl",outStage="rm"]=process.argv.slice(2);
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
const anchor="/// 🗃️ Publishes a sampled profile";
const source=once(current(attach),anchor,readFileSync(join(import.meta.dir,"ifc-original-wall-elevation-grid.rs.in"),"utf8")+anchor);
const fixture="            assert_eq!(flat, None);";
const tests=once(current(attachTests),fixture,fixture+`
            use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::{WallShape, attach::OriginalWallElevationGrid};
            let shape = WallShape { thickness: 0.3, length: 10.0, offset_left: 0.15, offset_right: 0.15, plan: None, has_joins: false };
            let mut grid = OriginalWallElevationGrid::new(shape, &axis, 2.0, 7.0, None, Some(&trimmed));
            for _ in 0..10_000 {
                if caller.turn(grant, |cx| Ok(grid.step(cx))).expect("wall elevation grid turn").expect("funded wall elevation grid") { break; }
            }
            let (station_count, summary) = grid.result().expect("published wall elevation grid");
            assert_eq!(station_count, 6);
            let stations = (0..station_count).map(|row|grid.station(row).expect("funded grid station")).collect::<Vec<_>>();
            assert_eq!(stations.iter().map(|point|point.s).collect::<Vec<_>>(),[0.0,0.5,1.0,9.0,9.5,10.0]);
            assert_eq!(stations[0].top,2.0+MIN_HEIGHT);
            assert_eq!(stations[5].top,3.75);
            assert_eq!((summary.base_z,summary.top_z,summary.clamped),(2.0,3.75,true));
            assert!((summary.side_area-8.750005).abs()<1e-12);
            for _ in 0..100_000 {
                if grid.terminal_is_empty() { break; }
                caller.retirement_turn(grant, |cx| Ok(grid.close_step(cx))).expect("wall elevation grid close turn").expect("funded wall elevation grid close");
            }
            assert!(grid.terminal_is_empty());
            assert!(grid.result().is_none());
            drop(grid);`);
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
