const fs=require("node:fs"),path=require("node:path"),cp=require("node:child_process");
const [mode,drawing,coords,fixtures]=process.argv.slice(2);
if (!["red","green"].includes(mode)) throw new Error("Specify a distinct red or green capture");
const dir=path.join(__dirname,"🗑️generated");
const crop=fs.readFileSync(drawing,"utf8");
const geometry=fs.readFileSync(coords,"utf8");
const required=(source,start,end)=>{
  const left=source.indexOf(start), right=source.indexOf(end,left);
  if(left<0||right<=left) throw new Error("Source block missing: "+start);
  return source.slice(left,right);
};
const fixture=JSON.parse(fs.readFileSync(fixtures,"utf8")).keyboardCrop;
const floating=value=>Number.isInteger(value)?value+".0":String(value);
const array=values=>"["+values.map(floating).join(", ")+"]";
const cases=fixture.map(f=>`#[test] fn ${f.name.replaceAll("-","_")}() { run(${array(f.size)}, ${f.rotate}, [${f.steps.map(step=>JSON.stringify(step)).join(", ")}], ${array(f.start)}, ${array(f.finish)}, ${array(f.box)}); }`);
const program=[
  required(geometry,"#[derive(Clone, Copy)]","pub fn cubic"),
  "struct PageSheet(PageViewport); impl PageSheet { fn viewport(&self, page: usize) -> Option<PageViewport> { (page == 0).then_some(self.0) } }",
  "#[derive(Clone, Copy)] struct PendingCrop { page: usize, rect: [f64;4] }",
  mode==="red" ? fs.readFileSync(path.join(dir,"keyboard-crop-original.rs"),"utf8") : [
    required(crop,"const CROP_MINIMUM","fn clamped"),
    required(crop,"fn page_clip","fn extend"),
    required(crop,"pub fn default_crop","fn stroke_layer"),
  ].join("\n"),
  `fn close(actual:[f64;4], expected:[f64;4]) { assert!(actual.into_iter().zip(expected).all(|(a,b)| (a-b).abs() < 1e-8), "{actual:?} vs {expected:?}"); }
fn run([w,h]:[f64;2], rotate:i32, steps:[[i8;2];2], initial:[f64;4], final_rect:[f64;4], raw_crop:[f64;4]) {
  let viewport = PageViewport::new([0.0,0.0,w,h], None, rotate, None, 0.0);
  let sheet = PageSheet(viewport);
  let start=default_crop(&sheet,0).unwrap();
  let end=steps.into_iter().fold(start,|crop,[dx,dy]|nudge_crop(&sheet,crop,dx,dy));
  close(start.rect,initial);
  close(end.rect,final_rect);
  let [x0,y0,x1,y1]=end.rect;
  let (l,b)=viewport.user_point(x0,y0);
  let (r,t)=viewport.user_point(x1,y1);
  close([l.min(r),b.min(t),l.max(r),b.max(t)],raw_crop);
}`,...cases].join("\n");
const stem=path.join(dir,"keyboard-crop-"+mode);
fs.writeFileSync(stem+".rs",program,{flag:"wx"});
const build=cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021","--test","-Awarnings",stem+".rs","-o",stem],{stdio:"inherit"});
if(build.status!==0) throw new Error("Compiler did not complete successfully");
const result=cp.spawnSync(stem,[],{encoding:"utf8"});
process.stdout.write(result.stdout);
if(mode==="red" ? result.status!==101 || (result.stdout.match(/min > max/g)??[]).length!==3 : result.status!==0) throw new Error("Unexpected native crop result");
