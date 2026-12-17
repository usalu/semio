import {mat2d} from "gl-matrix";import {dirname,join} from "node:path";import {fileURLToPath} from "node:url";import {strict as assert} from "node:assert";
const ticket=dirname(fileURLToPath(import.meta.url)),rows=[{name:"translation",matrix:[1,0,0,1,7,-4],x:2,y:3,width:40,height:20},{name:"rotated",matrix:[0,1,-1,0,17,9],x:2,y:3,width:40,height:20},{name:"sheared",matrix:[2,0.5,-0.75,3,7,-4],x:11,y:-6,width:4,height:3}];
for(const r of rows){let a=mat2d.fromValues(...r.matrix),t=mat2d.fromTranslation(mat2d.create(),[r.x,r.y]);r.expected=[...mat2d.multiply(mat2d.create(),a,t)];}
await Bun.write(join(ticket,"svg-image-placement-fixture.json"),JSON.stringify({schema:"semio.svg.image-placement.v1",cases:rows},null,2)+"\n");
let file=await Bun.file(join(ticket,"svg-image-placement.rs")).text(),a=file.indexOf("pub fn image_matrix("),b=file.indexOf("\npub fn apply(",a);assert.ok(a>=0&&b>a);let kernel=file.slice(a,b);
const float=n=>Number.isInteger(n)?n+".0":String(n);let tests=rows.map(r=>`{let p=ImagePlacement{x:${r.x}.,y:${r.y}.,width:${r.width}.,height:${r.height}.,transform:[${r.matrix.map(float).join(",")}]};let result=image_matrix(p).unwrap();for(a,b)in result.iter().zip([${r.expected.map(float).join(",")}]){assert!((a-b).abs()<0.00001)}}`).join("\n");
let rust=`#[derive(Clone,Copy)]struct ImagePlacement{x:f64,y:f64,width:f64,height:f64,transform:[f64;6]}#[derive(Debug)]struct ValueError;enum ValueRefusalKind{InvalidValue}impl ValueError{fn literal(_:ValueRefusalKind,_:&str)->Self{Self}}
${kernel}
fn main(){${tests}assert!(image_matrix(ImagePlacement{x:0.,y:0.,width:0.,height:2.,transform:[1.,0.,0.,1.,0.,0.]}).is_err());}
`;
const out=join(ticket,"🗑️generated"),filePath=join(out,"svg-image-placement-native.rs"),binary=join(out,"svg-image-placement-native");await Bun.write(filePath,rust);let c=Bun.spawn([join(process.env.HOME,".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"),"--edition=2021",filePath,"-o",binary],{stdout:"inherit",stderr:"inherit"});if(await c.exited)process.exit(1);c=Bun.spawn([binary],{stdout:"inherit",stderr:"inherit"});if(await c.exited)process.exit(1);console.log("actual placement kernel matches gl-matrix");
