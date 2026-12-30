import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = await mkdtemp(join(here,"🗑️generated","ellipse-"));
try {
  const shapeSource = await readFile(process.argv[2],"utf8");
  const from = shapeSource.indexOf("pub(super) struct EllipseAxes");
  const to = shapeSource.indexOf("/// 〰️ One curve entity",from);
  assert.ok(from>=0 && to>from);
  const model = shapeSource.slice(from,to);
  const cases = JSON.parse(await readFile(process.argv[3],"utf8"));
  const f64 = value => String(value).includes(".") ? String(value) : String(value)+".0";
  const points = rows => "["+rows.map(row=>"["+row.map(f64).join(",")+"]").join(",")+"]";
  const fns = cases.map((row,index)=>{
    const source = points(row.points);
    const third = row.points.length > 2 ? "points[2]" : `numeric(points[0],points[1],${f64(Number(row.input))})`;
    const params = row.points.length > 3 ? "(axes.parameter(points[3]),axes.parameter(points[4]))" : "(0.0,std::f64::consts::TAU)";
    return `#[test] fn scenario_${index}() {
      let points=${source};
      let axes=EllipseAxes::from_points(points[0],points[1],${third}).unwrap();
      assert_eq!(axes.major,${points([row.major])}[0]);
      close(axes.ratio,${f64(row.ratio)});
      let (start,end)=${params};
      let sweep=(end-start).rem_euclid(std::f64::consts::TAU);
      let span=if sweep.abs()<1e-12 {std::f64::consts::TAU} else {sweep};
      for (index,expected) in ${points(row.samples)}.into_iter().enumerate() {
        let got=axes.point(start+span*index as f64/2.0);
        close(got[0],expected[0]);
        close(got[1],expected[1]);
      }
    }`;
  }).join("\n");
  const rust = "mod retained { type Point = [f64; 2];\n"+model+"}\n"
    +"use retained::EllipseAxes;\n"
    +"fn close(got:f64,want:f64){assert!((got-want).abs()<1e-8,\"{got} != {want}\");}\n"
    +"fn numeric(center:[f64;2],end:[f64;2],value:f64)->[f64;2] {let [x,y]=[end[0]-center[0],end[1]-center[1]];let length=x.hypot(y);let radius=if value<=1.0 {length*value}else{value};[center[0]-y/length*radius,center[1]+x/length*radius]}\n"
    +fns;
  const source = join(root,"axis.rs"), test = join(root,process.platform==="win32"?"axis.exe":"axis");
  await writeFile(source,rust);
  execFileSync("repo",["tools","exec","--light","rustc","--","--edition=2024","--test",source,"-o",test],{stdio:"inherit"});
  execFileSync(test,{stdio:"inherit"});
} finally {
  await rm(root,{recursive:true,force:true});
}
