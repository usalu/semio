const fs=require("node:fs");
const path=require("node:path");
const assert=require("node:assert/strict");
const {spawnSync}=require("node:child_process");
const {DatabaseSync}=require("node:sqlite");
const [page]=process.argv.slice(2);
const source=fs.readFileSync(path.join(page,"🖼️page-picture/🦀️.rs"),"utf8");
const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,"pdf-raster-image-viewport-fixtures.json"),"utf8"));
const db=new DatabaseSync(":memory:");
const visibility=db.prepare("SELECT ? > 0 AND ? > 0 AND ? > 0 AND max(?, ?) < min(?, ?) AND max(?, ?) < min(?, ?) AS visible");
for (const row of fixture) {
  const [x,y,w,h]=row.rect;
  const [left,top,right,bottom]=row.clips.reduce(([l,t,r,b],[gl,gt,gr,gb]) => [Math.max(l,gl),Math.max(t,gt),Math.min(r,gr),Math.min(b,gb)],row.frame);
  assert.equal(Boolean(visibility.get(w,h,row.opacity,left,x,right,x+w,top,y,bottom,y+h).visible),row.expected,row.name);
}
const guard = source.match(/^fn image_intersects\([\s\S]+?\n\}/m)?.[0];
assert.ok(guard,"The viewport refusal must be present in PageRaster");
assert.ok(source.indexOf("if !image_intersects(&corners") < source.indexOf(".and_then(image_source)"));
const code = [
"type Point=(f64,f64);",
guard,
"fn main() {",
...fixture.map(row => {
  const [x,y,w,h]=row.rect;
  const [left,top,right,bottom]=row.clips.reduce(([l,t,r,b],[gl,gt,gr,gb]) => [Math.max(l,gl),Math.max(t,gt),Math.min(r,gr),Math.min(b,gb)],row.frame);
  const number = value => Number.isInteger(value) ? value+".0" : String(value);
  const points = [[x,y],[x+w,y],[x+w,y+h],[x,y+h]].map(pair => "(" + pair.map(number) + ")");
  return "assert_eq!(image_intersects(&[" + points + "], [" + [left,top,right,bottom].map(number) + "], " + number(row.opacity) + ", " + number(w) + ", " + number(h) + "), " + row.expected + "," + JSON.stringify(row.name) + ");";
}),
"}"].join("\n");
const output=path.join(__dirname,"🗑️generated");
const sourcePath=path.join(output,"pdf-raster-image-viewport-check.rs");
const binary=path.join(output,process.platform==="win32"?"pdf-raster-image-viewport-check.exe":"pdf-raster-image-viewport-check");
fs.writeFileSync(sourcePath,code);
const run=(exe,args)=>spawnSync(exe,args,{stdio:"inherit"}).status;
assert.equal(run("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",sourcePath,"-o",binary]),0);
assert.equal(run(binary,[]),0);
console.log("The exact raster admission and independent SQLite overlap test passed",fixture.length,"cases.");
