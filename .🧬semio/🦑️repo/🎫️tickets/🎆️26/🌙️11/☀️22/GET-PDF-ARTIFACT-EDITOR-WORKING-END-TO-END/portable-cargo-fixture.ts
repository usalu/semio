import {createHash} from "node:crypto";
import {Database} from "bun:sqlite";
import {copyFileSync,constants,lstatSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync,renameSync,symlinkSync,unlinkSync} from "node:fs";
import {join,resolve,relative,isAbsolute,basename} from "node:path";
import {createRequire} from "node:module";
import {isDeepStrictEqual} from "node:util";
import {provenanceOf} from "../../../🌙️12/☀️23/NOTE-INFINITE-CANVAS-PRODUCTION-READY/🐍️stage-note-component.ts";
import {verifySiteSeal} from "./static-site-seal.mjs";
import {readStaticCoreProof} from "./static-core-proof.mjs";

const require=createRequire(join(process.cwd(),"package.json")),Ajv=require("ajv"),assert=require("node:assert/strict");
const area=join(import.meta.dir,"🗑️generated"),capturePath=join(area,"rel5.json"),site=join(area,"out3");
const schema=JSON.parse(readFileSync(join(import.meta.dir,"portable-cargo-binding.schema.json"),"utf8"));
const caseSchema=JSON.parse(readFileSync(join(import.meta.dir,"portable-cargo-cases.schema.json"),"utf8"));
const cases=JSON.parse(readFileSync(join(import.meta.dir,"portable-cargo-cases.json"),"utf8"));
const ajv=new Ajv({strict:false}),valid=ajv.compile(schema),validCases=ajv.compile(caseSchema);
assert.ok(validCases(cases),JSON.stringify(validCases.errors));
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const captureBytes=readFileSync(capturePath),captureHash=hash(captureBytes),capture=JSON.parse(captureBytes.toString("utf8"));
const seal=JSON.parse(readFileSync(join(area,"rel5-site-seal.json"),"utf8")),proof=JSON.parse(readFileSync(join(area,"rel5-coreproof.json"),"utf8"));
assert.equal(seal.site,"out3");assert.equal(proof.captureSha256,captureHash);readStaticCoreProof(proof);
await verifySiteSeal(site,captureHash,seal);
const component=JSON.parse(readFileSync(join(site,"🔌️plugin-modules","📘️stdio-pdf","🧾️receipt.json"),"utf8"));
assert.equal(component.schema,"semio.plugin.component-receipt/v1");assert.equal(component.wasmSha256,proof.componentSha256);
const name="semio-hub-stdio-pdf-1-7-editor-prototype-component",unitName=name.replaceAll("-","_");
const units=capture.graph.units.filter((u:any)=>u.packageName===name&&u.platform==="wasm32-wasip2"&&u.kind==="library"&&u.operation==="build");
assert.equal(units.length,1);const p=units[0].compilerProfile;
const profile={name:p.name,optLevel:p.opt_level,codegenUnits:p.codegen_units,lto:p.lto,target:"wasm32-wasip2"};
const trusted={captureSha256:captureHash,receiptSha256:capture.receipt.sha256,siteName:seal.site,siteSha256:seal.sha256,componentSha256:component.wasmSha256,sourceTreeSha256:component.sourceTreeDigest,provenanceSha256:component.provenanceSha256,profile};
const sql=new Database(":memory:"),match=sql.query("select json_extract(?1, '$.name')=?2 and json_extract(?1, '$.optLevel')=?3 and json_extract(?1, '$.codegenUnits')=?4 and json_extract(?1, '$.lto')=?5 as ok");
assert.equal((match.get(JSON.stringify(profile),"dev","s",16,"thin") as {ok:number}).ok,1);
assert.equal((match.get(JSON.stringify(profile),"dev","s",32,"thin") as {ok:number}).ok,0);sql.close();
const manifest={schema:"semio.test.portable-cargo-binding/v1",...trusted,receiptFile:"receipt.json"};
function detached(binding:any,root:string){
 if(!valid(binding))throw Error("invalid binding schema");
 for(const key of ["captureSha256","receiptSha256","siteName","siteSha256","componentSha256","sourceTreeSha256","provenanceSha256","profile"])if(!isDeepStrictEqual(binding[key],(trusted as any)[key]))throw Error("trusted binding mismatch: "+key);
 if(capture.schema!=="semio.cargo.capture/v1"||capture.exit?.status!==0||!isAbsolute(capture.receipt?.path)||!isAbsolute(capture.sourceRoot)||capture.receipt.sha256!==binding.receiptSha256||hash(captureBytes)!==binding.captureSha256)throw Error("capture invalid");
 const file=join(root,binding.receiptFile),st=lstatSync(file),rel=relative(realpathSync(root),realpathSync(file));
 if(!st.isFile()||st.isSymbolicLink()||isAbsolute(rel)||rel.startsWith("..")||basename(file)!=="receipt.json")throw Error("receipt path invalid");
 const bytes=readFileSync(file);if(hash(bytes)!==binding.receiptSha256)throw Error("receipt digest");
 const observed=JSON.parse(bytes.toString("utf8"));
 if(observed.schema!=="semio.cargo.provenance-receipt/v1"||observed.status!==0||observed.cancelled!==false||!isDeepStrictEqual(capture.command,observed.args))throw Error("receipt command");
 const found=observed.units.filter((u:any)=>u.message?.reason==="compiler-artifact"&&u.message?.target?.name===unitName&&u.message?.target?.crate_types?.includes("cdylib"));
 if(found.length!==1)throw Error("unit identity");
 const unit=found[0],expected=join(capture.sourceRoot,"🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️pdf17-editor-prototype/📦️packages/🦀️rust/Cargo.toml");
 if(!isAbsolute(unit.message.manifest_path)||resolve(unit.message.manifest_path)!==resolve(expected))throw Error("manifest identity");
 const artifacts=unit.artifacts.filter((a:any)=>typeof observed.strings[a.path]==="string"&&basename(observed.strings[a.path])===unitName+".wasm");
 if(artifacts.length!==1||!isAbsolute(observed.strings[artifacts[0].path])||!unit.message.filenames.includes(observed.strings[artifacts[0].path])||artifacts[0].sha256!==binding.componentSha256)throw Error("artifact identity");
 const actual=provenanceOf(bytes.toString("utf8"),capture.sourceRoot,"prototype").provenance;
 if(actual.sourceTreeDigest!==binding.sourceTreeSha256||actual.root!==binding.provenanceSha256)throw Error("source cut mismatch");
 return {sources:actual.sources.length};
}
const original=readFileSync(capture.receipt.path),before=hash(captureBytes);
assert.equal(hash(original),trusted.receiptSha256);
const scratch=mkdtempSync(join(area,"portable-cargo-"));
try {
 copyFileSync(capture.receipt.path,join(scratch,"receipt.json"),constants.COPYFILE_EXCL);
 const mutations:any={none:()=>{},siteName:(b:any)=>{b.siteName="wrong"},siteSha256:(b:any)=>{b.siteSha256="0".repeat(64)},captureSha256:(b:any)=>{b.captureSha256="0".repeat(64)},receiptSha256:(b:any)=>{b.receiptSha256="0".repeat(64)},receiptBytes:()=>{writeFileSync(join(scratch,"receipt.json"),"bad")},profile:(b:any)=>{b.profile.codegenUnits++},sourceTreeSha256:(b:any)=>{b.sourceTreeSha256="0".repeat(64)},provenanceSha256:(b:any)=>{b.provenanceSha256="0".repeat(64)},componentSha256:(b:any)=>{b.componentSha256="0".repeat(64)},receiptFile:(b:any)=>{b.receiptFile="../receipt.json"},symlink:()=>{renameSync(join(scratch,"receipt.json"),join(scratch,"real.json"));symlinkSync("real.json",join(scratch,"receipt.json"))}};
 for(const row of cases.rows){const b=structuredClone(manifest);mutations[row.mutation](b);let result;try{result=detached(b,scratch)}catch{}assert.equal(Boolean(result),row.accepted,row.name);if(row.mutation==="none")assert.ok(result.sources>1000);if(row.mutation==="receiptBytes")copyFileSync(capture.receipt.path,join(scratch,"receipt.json"));if(row.mutation==="symlink"){unlinkSync(join(scratch,"receipt.json"));renameSync(join(scratch,"real.json"),join(scratch,"receipt.json"))}}
 assert.equal(hash(readFileSync(capturePath)),before);assert.equal(hash(readFileSync(capture.receipt.path)),trusted.receiptSha256);
 console.log("Rel5 original capture and relocated receipt validated against exact site, profile and source provenance; 11 misbindings refused; SQLite profile oracle passed");
} finally {rmSync(scratch,{recursive:true,force:true})}
