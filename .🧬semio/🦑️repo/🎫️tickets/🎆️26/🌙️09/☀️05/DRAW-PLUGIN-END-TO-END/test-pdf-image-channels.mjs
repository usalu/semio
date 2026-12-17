import assert from "node:assert/strict";
import { dirname, join, resolve } from "node:path";
const [staged,fixturePath,work] = Bun.argv.slice(2);
const lane = resolve(".cache/b/r/m/u/l/pf4b90");
const paths = new Set();
let persistent;
for await (const path of new Bun.Glob("**/*.{rlib,rmeta,dylib}").scan({cwd:lane,absolute:true})) {
  paths.add(dirname(path));
  if (path.endsWith("libsemio_framework_value_persistent-da3a69027cfb85c4.rlib")) persistent=path;
}
assert.ok(persistent,"missing warmed persistent list");
const fixture = await Bun.file(fixturePath).json();
const patch = await Bun.file(staged).text();
const added = patch.split("\n").filter(line=>line.startsWith("+")&&!line.startsWith("+++")).map(line=>line.slice(1)).join("\n");
const start = added.indexOf("fn image_channels(");
const end = added.indexOf("\n}",start)+2;
assert.ok(start>=0&&end>start,"missing exact PDF source fragment");
const source = [
  "use semio_framework_value_persistent::list::PagedList;",
  added.slice(start,end),
  "fn main() {",
  "let mut stream = Vec::new();",
  "for count in "+JSON.stringify(fixture.counts)+" {",
  "let source:Vec<[u8;4]>=(0..count).map(|i| {",
  "let bias="+JSON.stringify(fixture.rgba)+";",
  "let stride="+JSON.stringify(fixture.stride)+";",
  "std::array::from_fn(|ch| (bias[ch]+i*stride[ch]) as u8)",
  "}).collect();",
  "let source: PagedList<[u8;4],{usize::MAX}>=source.into();",
  "for grant in "+JSON.stringify(fixture.grants)+" {",
  "for alpha in [false,true] {",
  "let size=count*if alpha {1}else{3};",
  "let mut result=vec![0;size];",
  "for offset in (0..size).step_by(grant) { let end=(offset+grant).min(size); image_channels(&source,offset,alpha,&mut result[offset..end]).unwrap(); }",
  "assert!(image_channels(&source,size,alpha,&mut [0]).is_err());",
  "assert!(image_channels(&source,size,alpha,&mut []).is_ok());",
  "stream.extend_from_slice(&result);",
  "}}}",
  "std::fs::write(std::env::args_os().nth(1).unwrap(),stream).unwrap();",
  "}",
].join("\n");
const output = join(work,"pdf-image-channel-test");
const capture = join(work,"pdf-image-channel.raw");
const rust = Bun.spawnSync(["rustup","which","--toolchain","nightly-2026-07-20","rustc"]);
assert.equal(rust.exitCode,0,rust.stderr.toString());
const compile = Bun.spawn([rust.stdout.toString().trim(),"--edition=2021","-O","-","-o",output,"--extern","semio_framework_value_persistent="+persistent.replace(/\.rlib$/, ".rmeta"),"--extern","semio_framework_value_persistent="+persistent,
  ...[...paths].flatMap(dir=>["-L","dependency="+dir])],{stdin:"pipe",stdout:"inherit",stderr:"inherit"});
compile.stdin.write(source);
compile.stdin.end();
assert.equal(await compile.exited,0);
const run = Bun.spawn([output,capture],{stdout:"inherit",stderr:"inherit"});
assert.equal(await run.exited,0);
const sharp = (await import("sharp")).default;
const expected=[];
for (const count of fixture.counts) {
  const rgba=Buffer.from(Array.from({length:count*4},(_,i)=>(fixture.rgba[i%4]+Math.floor(i/4)*fixture.stride[i%4])&255));
  const options={raw:{width:count,height:1,channels:4}};
  const rgb=await sharp(rgba,options).removeAlpha().raw().toBuffer();
  const alpha=await sharp(rgba,options).extractChannel(3).raw().toBuffer();
  for (const grant of fixture.grants) expected.push(rgb,alpha);
}
const bytes=Buffer.from(await Bun.file(capture).arrayBuffer());
assert.deepEqual(bytes,Buffer.concat(expected));
console.log(JSON.stringify({scenarios:fixture.counts.length*fixture.grants.length*fixture.channels.length,exactProjectedBytes:bytes.length}));
