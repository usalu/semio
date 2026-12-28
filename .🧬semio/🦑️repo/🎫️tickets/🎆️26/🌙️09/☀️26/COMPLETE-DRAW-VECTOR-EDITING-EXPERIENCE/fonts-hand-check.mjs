// Replays the shared font fixtures under Node with type stripping (not the test runner). Run from the repository root.
import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
import {resolve} from "node:path";
const load=path=>import(pathToFileURL(resolve(path)).href);
const F="🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font";
const G="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📝️text/🗂️fonts";
const json=path=>JSON.parse(readFileSync(path,"utf8"));
const equal=(a,b,what)=>{if(JSON.stringify(a)!==JSON.stringify(b))throw Error(`${what}: ${JSON.stringify(a)} != ${JSON.stringify(b)}`);};
const library=await load(F+"/🗂️library/🟦️.ts"),identity=await load(F+"/🪪️identity/🟦️.ts");
const ids=json(F+"/🪪️identity/🧪️tests/🧫️fixtures/🔣️.json"),law=json(F+"/🗂️library/🧪️tests/🧫️fixtures/🔣️.json");
for(const{file,...expected}of ids.faces)equal(identity.fontIdentity(readFileSync("🧰️framework/"+file)),expected,file);
for(const row of ids.refused){let said="";try{identity.fontIdentity(new Uint8Array(row.bytes));}catch(error){said=error.message;}equal(said,row.code,row.name);}
const families=library.fontFamilies(law.faces);
equal(families.map(f=>({name:f.name,order:f.faces.map(face=>face.face)})),law.families,"families");
for(const row of law.choices){const choice=library.chooseFace(families,row.family,row.weight,row.italic,"Fallback");equal([choice.face,choice.notice?.en.includes("missing")??null],[row.face,row.notice===null?null:row.notice==="missing"],`${row.family} ${row.weight}`);}
for(const file of law.accepted){
  const bytes=new Uint8Array(readFileSync("🧰️framework/"+file)),id=library.admitFont(bytes,[],0);
  for(const row of law.permissions){
    const copy=bytes.slice(),view=new DataView(copy.buffer);
    for(let i=0;i<view.getUint16(4);i++)if(String.fromCharCode(...copy.subarray(12+i*16,16+i*16))==="OS/2")view.setUint16(view.getUint32(20+i*16)+8,row.fsType);
    let said=null;try{library.admitFont(copy,[],0);}catch(error){said=error.message;}
    equal(said,row.code,`${file} fsType ${row.fsType}`);
  }
  let said="";try{library.admitFont(bytes.subarray(0,bytes.length-1024),[],0);}catch(error){said=error.message;}
  equal(said,"font.truncated",file);
}
console.log("identity and library: ok");
const fonts=await load(G+"/🟦️.ts"),draw=json(G+"/🧪️tests/🧫️fixtures/🔣️.json");
for(const row of draw.lists)equal(fonts.fontEntries(draw.bundled,draw.carried,draw.named,row.query).map(e=>[e.family,e.missing,e.weights,e.italic]),row.rows,"list "+row.query);
for(const row of draw.resolutions){const r=fonts.resolveTextFont(row.family===null?undefined:{family:row.family,weight:row.weight},row.italic,"Anta",draw.carried);equal([r.asset,r.notice?.en.includes("is missing")??null],[row.asset,row.notice===null?null:row.notice==="missing"],"resolve "+row.family);}
const bytes=new Uint8Array(readFileSync("🧰️framework/"+draw.intake)),intake=new fonts.FontIntake(bytes,[],0);let total=0;
for(let step=intake.step();step!==null;step=intake.step())total+=step.chunk.length;
const{asset}=intake.finish();equal([total,asset.family,asset.byteSize,/^[0-9a-f]{64}$/.test(asset.root)],[bytes.length,"Libertinus Serif",bytes.length,true],"intake");
console.log("draw fonts: ok");
