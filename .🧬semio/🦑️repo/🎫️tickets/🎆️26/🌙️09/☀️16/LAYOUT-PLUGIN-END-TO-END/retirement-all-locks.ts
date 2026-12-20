import {readFileSync,writeFileSync} from "node:fs";
const found=Bun.spawnSync(["rg","-l","^name = \"semio-plugin-composition-publication\"$","--hidden","-g","Cargo.lock","-g","!.cache/**","-g","!.🧬semio/**","-g","!**/node_modules/**"]);
if(found.exitCode!==0)throw Error(found.stderr.toString());
const paths=found.stdout.toString().trim().split("\n"), split=(s:string)=>s.split(/(?=\[\[package\]\]\n)/u), name=(b:string)=>b.match(/^\[\[package\]\]\nname = "([^"]+)"/u)?.[1];
const loan="semio-framework-value-native-decoding-loan", composition="semio-plugin-composition-publication",reference=split(readFileSync("Cargo.lock","utf8")).find(x=>name(x)===loan);
if(!reference)throw Error("missing loan reference");
const changes=[];
for(const path of paths){
 const before=readFileSync(path,"utf8"), parts=split(before), i=parts.findIndex(x=>name(x)===composition), old=' "semio-framework-value-native-decoding",', next=` "${loan}",`;
 if(i<0)throw Error(`${path}: missing composition`);
 const prior=[old, ' "semio-framework-value-native-decoding-retirement",']; const hit=prior.filter(x=>parts[i].includes(x)); if(hit.length===1)parts[i]=parts[i].replace(hit[0],next); else if(hit.length||!parts[i].includes(next))throw Error(`${path}: unexpected dependencies`);
 if(!parts.some(x=>name(x)===loan)){
  const parsed=Bun.TOML.parse(before), names=new Set(parsed.package.map((p:any)=>p.name)), source=Bun.TOML.parse(reference);
  for(const d of source.package[0].dependencies??[])if(!names.has(d.split(" ")[0]))throw Error(`${path}: missing loan dependency ${d}`);
  const at=parts.findIndex(x=>name(x) && name(x)!>loan);if(at<0)throw Error(`${path}: cannot place package`);parts.splice(at,0,reference);
 }
 const after=parts.join(""); Bun.TOML.parse(after);if(after!==before)changes.push({path,before,after});
}
for(const c of changes){if(readFileSync(c.path,"utf8")!==c.before)throw Error(`${c.path}: concurrently changed`);writeFileSync(c.path,c.after);}
console.log(`Checked ${paths.length} lockfiles; changed ${changes.length}.`);
