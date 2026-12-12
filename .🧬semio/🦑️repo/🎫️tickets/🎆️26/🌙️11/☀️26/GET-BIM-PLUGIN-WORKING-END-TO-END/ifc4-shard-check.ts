import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
import {Database} from "bun:sqlite";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc");
const {renderRustCatalog}=await import(root+"/📚️catalog/🛠️extract/🦀️render.ts");
const {ifc4Catalog}=await import(root+"/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts");
const {extractExpressCatalog}=await import(root+"/📚️catalog/🛠️extract/🟦️.ts");
const sourceRoot=root+"/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📚️catalog",source=readFileSync(sourceRoot+"/IFC4.exp","utf8"),manifest=JSON.parse(readFileSync(sourceRoot+"/source.json","utf8")),extracted=extractExpressCatalog(source,manifest);
console.log(JSON.stringify({sourceDigestMatches:createHash("sha256").update(source).digest("hex")===manifest.source.sha256,entityMatches:JSON.stringify(extracted.entities.IFCMIRROREDPROFILEDEF)===JSON.stringify(ifc4Catalog.entities.IFCMIRROREDPROFILEDEF),functionsMatch:["IFCCONSTRAINTSPARAMBSPLINE","IFCGETBASISSURFACE","IFCMAKEARRAYOFARRAY"].map(name=>[name,extracted.functions[name]===ifc4Catalog.functions[name]])}));
const corpus=JSON.parse(readFileSync(root+"/📚️catalog/🛠️extract/🧪️tests/🦀️native/🔣️.json","utf8")).catalogs.find((row:{name:string})=>row.name==="IFC4");
const normalized=(s:string)=>s.replace(/--[^\n]*/g,"").replace(/\s+/g," ").trim();
const comparable=(s:string)=>s.replace(/("(?:\\.|[^"\\])*")/g,(_match,value)=>JSON.stringify(normalized(JSON.parse(value))));
const db=new Database(":memory:");
db.exec("create table expected(kind text,name text,digest text,primary key(kind,name));create table observed(kind text,name text,digest text,primary key(kind,name));create table baseline(kind text,name text,digest text,primary key(kind,name))");
for(const row of corpus.rows)db.query("insert into expected values(?,?,?)").run(row.kind,row.key,row.sha256);
for(const boundary of [262144,131072]){
 db.exec("delete from observed");const result=renderRustCatalog(ifc4Catalog,{maximumSourceBytes:boundary});if(boundary===262144){const bad=result.components.filter((x:{folder:string;rust:string})=>readFileSync(root+"/"+corpus.path+"/🧩️components/"+x.folder+"/🦀️.rs","utf8")!==x.rust);console.log(JSON.stringify({physicalMismatches:bad.map((x:{folder:string})=>x.folder)}));for(const x of bad){const a=readFileSync(root+"/"+corpus.path+"/🧩️components/"+x.folder+"/🦀️.rs","utf8").split("\n"),b=x.rust.split("\n");for(let i=0;i<Math.min(a.length,b.length);i++){if(a[i]===b[i])continue;let p=0;while(p<a[i]!.length&&p<b[i]!.length&&a[i]![p]===b[i]![p])p++;console.log(JSON.stringify({folder:x.folder,line:i+1,normalizedEqual:comparable(a[i]!)===comparable(b[i]!),offset:p,physical:a[i]!.slice(Math.max(0,p-70),p+180),generated:b[i]!.slice(Math.max(0,p-70),p+180)}));}}}
 for(const component of result.components){if(Buffer.byteLength(component.rust)>boundary)throw Error("boundary exceeded");for(const line of component.rust.split("\n")){const match=line.match(/^(entities|types|functions|rules)\.insert\(("(?:\\.|[^"\\])*")/);if(match)db.query("insert into observed values(?,?,?)").run(match[1],JSON.parse(match[2]!),createHash("sha256").update(line).digest("hex"));}}
 const missing=db.query("select * from expected except select * from observed").all(),extra=db.query("select * from observed except select * from expected").all();console.log(JSON.stringify({boundary,missing,extra}));
 if(boundary===262144)db.exec("insert into baseline select * from observed");else if(db.query("select * from baseline except select * from observed").all().length||db.query("select * from observed except select * from baseline").all().length)throw Error("re-sharding changed a declaration");
 console.log(JSON.stringify({boundary,components:result.components.length,entityComponents:result.components.filter((x:{kind:string})=>x.kind==="entities").length,rows:corpus.rows.length,oracle:"sqlite"}));
}
db.close();
