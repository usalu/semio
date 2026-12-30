"use strict";
const fs=require("node:fs"),path=require("node:path"),ts=require("typescript"),assert=require("node:assert/strict");
const files=["assemble-current-release.cjs","seal-pages-release.ts","wait-static-candidate.cjs","reconcile-pages-acceptance.mjs"];
const original=Object.fromEntries(files.map(f=>[f,fs.readFileSync(path.join(__dirname,f),"utf8")]));
const output={...original};
function edit(file,before,after){let t=output[file];assert.equal(t.split(before).length,2,"source drift in "+file+": "+before);output[file]=t.replace(before,after)}
let f=files[0];
edit(f,'const { readFileSync } = require("node:fs");','const { readFileSync, lstatSync } = require("node:fs");');
edit(f,'const [, , name, compiler, siteName = "out"] = process.argv;','const [, , name, compiler, siteName = "out", proofName = name, extra] = process.argv;');
edit(f,'!/^[a-z][a-z0-9-]{0,14}$/u.test(siteName)) {','!/^[a-z][a-z0-9-]{0,14}$/u.test(siteName) || !/^[a-z][a-z0-9-]{0,40}$/u.test(proofName) || extra !== undefined) {');
edit(f,'const capture = join(area, name + ".json");','const capture = join(area, name + ".json");\nfunction exists(path) { try { lstatSync(path); return true; } catch (error) { if (error.code === "ENOENT") return false; throw error; } }\nif (proofName !== name && [siteName, proofName + ".json", proofName + "-coreproof.json", proofName + "-site-seal.json"].some(path => exists(join(area, path)))) throw new Error("Candidate site or proof identity already exists");');
edit(f,'  return true;\n}\n\nfunction repo(args)', '  if (proofName !== name) {\n    const received = readFileSync(payload.receipt.path);\n    if (createHash("sha256").update(received).digest("hex") !== payload.receipt.sha256) throw new Error("Cargo provenance receipt digest changed");\n    require("./carrier-profile-check.cjs").verifyCarrier(payload, JSON.parse(received));\n  }\n  return true;\n}\n\nfunction repo(args)');
edit(f,'join(area, siteName)]);','join(area, siteName), ...(proofName === name ? [] : [proofName])]);');
f=files[1];
edit(f,'const [capture, site] = process.argv.slice(2);','const [capture, site, requestedProof, extra] = process.argv.slice(2);');
edit(f,'const name = basename(capture, ".json");','const name = basename(capture, ".json");\nconst proofName = requestedProof ?? name;');
edit(f,'if (!/^[a-z][a-z0-9-]{0,40}$/u.test(name) || resolve(capture)', 'if (extra !== undefined || !/^[a-z][a-z0-9-]{0,40}$/u.test(proofName) || !/^[a-z][a-z0-9-]{0,40}$/u.test(name) || resolve(capture)');
edit(f,'join(area, name + "-coreproof.json")','join(area, proofName + "-coreproof.json")');
edit(f,'join(area, name + "-site-seal.json")','join(area, proofName + "-site-seal.json")');
f=files[2];
edit(f,'const [release, site, prefix, option] = process.argv.slice(2);','const [release, site, prefix, ...options] = process.argv.slice(2);\nconst proofOptions = options.filter(option => option.startsWith("--proof="));\nconst proof = proofOptions.length === 1 ? proofOptions[0].slice(8) : release;\nconst isPlan = options.includes("--plan");');
edit(f,'!/^'+"[a-z]"+'[a-z0-9-]{0,16}$/u.test(prefix ?? "") || (option && option !== "--plan")) {','!/^[a-z][a-z0-9-]{0,16}$/u.test(prefix ?? "") || !/^[a-z][a-z0-9-]{0,40}$/u.test(proof ?? "") || proofOptions.length > 1 || options.filter(option => option === "--plan").length > 1 || options.some(option => option !== "--plan" && !option.startsWith("--proof="))) {');
edit(f,'const log = join(generated, release + "-run.log");','const log = join(generated, proof + "-run.log");');
edit(f,'const sealPath = join(generated, release + "-site-seal.json");','const sealPath = join(generated, proof + "-site-seal.json");');
edit(f,'["--core-proof", join(generated, release + "-coreproof.json")]','["--core-proof", join(generated, proof + "-coreproof.json")]');
edit(f,'!existsSync(join(generated, release + "-coreproof.json"))','!existsSync(join(generated, proof + "-coreproof.json"))');
edit(f,'if (option === "--plan") {','if (isPlan) {');
f=files[3];
edit(f,'async function reconcile(release, siteName, prefix) {','async function reconcile(release, siteName, prefix, proofName = release) {');
edit(f,'release, siteName, prefix, "--plan"],','release, siteName, prefix, "--plan", ...(proofName === release ? [] : ["--proof=" + proofName])],');
edit(f,'join(generated, release + "-coreproof.json")','join(generated, proofName + "-coreproof.json")');
edit(f,'join(generated, release + "-site-seal.json")','join(generated, proofName + "-site-seal.json")');
edit(f,'const [release, site, prefix, extra] = process.argv.slice(2);','const [release, site, prefix, proofName = release, extra] = process.argv.slice(2);');
edit(f,'!/^[a-z][a-z0-9-]{0,16}$/u.test(prefix ?? "")) {','!/^[a-z][a-z0-9-]{0,16}$/u.test(prefix ?? "") || !/^[a-z][a-z0-9-]{0,40}$/u.test(proofName ?? "")) {');
edit(f,'await reconcile(release, site, prefix);','await reconcile(release, site, prefix, proofName);');
edit(f,'return { release, site, componentSha256: verified.component, siteSha256: verifiedSite.sha256, groups, pass: groups.every(group => group.pass) };','return { release, ...(proofName === release ? {} : { proofName }), site, componentSha256: verified.component, siteSha256: verifiedSite.sha256, groups, pass: groups.every(group => group.pass) };');
for (const name of files){const parsed=ts.createSourceFile(name,output[name],ts.ScriptTarget.Latest,true,name.endsWith(".ts")?ts.ScriptKind.TS:ts.ScriptKind.JS);assert.equal(parsed.parseDiagnostics.length,0,name+" syntax");}
const input=JSON.parse(fs.readFileSync(path.join(__dirname,"separate-proof-cases.json"),"utf8"));
const schema=JSON.parse(fs.readFileSync(path.join(__dirname,"separate-proof-schema.json"),"utf8"));
const valid=new (require("ajv"))().compile(schema);assert.ok(valid(input),JSON.stringify(valid.errors));
const {DatabaseSync}=require("node:sqlite"),db=new DatabaseSync(":memory:");db.exec("create table occupied(name text primary key)");
for(const row of input.rows){
 const proof=row.proof??row.capture;
 const syntax=/^[a-z][a-z0-9-]{0,40}$/.test(row.capture)&&/^[a-z][a-z0-9-]{0,14}$/.test(row.site)&&/^[a-z][a-z0-9-]{0,40}$/.test(proof);
 db.exec("delete from occupied");for(const name of row.existing)db.prepare("insert into occupied values(?)").run(name);
 const candidates=[row.site,proof+".json",proof+"-coreproof.json",proof+"-site-seal.json"];
 const collisions=db.prepare("select count(*) as n from occupied where name in (?,?,?,?)").get(...candidates).n;
 assert.equal(syntax && (proof===row.capture||collisions===0),row.accept,JSON.stringify(row));
}
assert.ok(output[files[3]].includes('readFile(join(generated, release + ".json"))'));
assert.ok(output[files[3]].includes('update(capture).digest("hex") !== proof.captureSha256'));
assert.ok(output[files[0]].includes('verifyCarrier(payload, JSON.parse(received))'));
console.log("checked four anchored candidate transforms and syntax; AJV + SQLite identity cases passed");

const vm=require("node:vm");
function watcherPlan(text,args){
 let result,exit=false;const proc={argv:["node","watch",...args],once(){},exit(code){assert.equal(code,0);exit=true;throw "finished"},env:{}};
 try{vm.runInNewContext(text,{require,process:proc,__dirname,console:{log(value){result=value}},setTimeout,clearTimeout,Buffer})}catch(e){if(e!=="finished")throw e}
 assert.ok(exit);return JSON.parse(result);
}
const before=watcherPlan(original["wait-static-candidate.cjs"],["rel28","out22","r28","--plan"]);
const same=watcherPlan(output["wait-static-candidate.cjs"],["rel28","out22","r28","--plan"]);
assert.deepEqual(same,before,"default watcher plan");
const alias=watcherPlan(output["wait-static-candidate.cjs"],["rel28","gz9","gz","--plan","--proof=rel28gz9"]);
assert.ok(alias.log.endsWith("/rel28gz9-run.log"));
assert.ok(alias.jobs.find(x=>x.name==="repeat").args.some(x=>x.endsWith("/rel28gz9-coreproof.json")));
assert.equal(alias.jobs.length,before.jobs.length);
console.log("default watcher plan is unchanged; alternate proof routes repeat and log separately");

if(process.argv.includes("--emit-patch")){
 const {createTwoFilesPatch}=require("diff");
 const patch=files.map(name=>createTwoFilesPatch("a/"+name,"b/"+name,original[name],output[name],"","",{context:3})).join("");
 const destination=path.join(__dirname,"🗑️generated","separate-proof-r2.patch");
 fs.writeFileSync(destination,patch,{flag:"wx"});
 console.log("wrote "+destination);
}

const {createHash}=require("node:crypto");
const hash=x=>createHash("sha256").update(x).digest("hex");
db.exec("create table bindings(capture_digest text, proof_digest text, site text, sealed_site text)");
for(const row of [["capture","capture","gz9","gz9",1],["capture","changed","gz9","gz9",0],["capture","capture","gz9","other",0]]){
 db.exec("delete from bindings");db.prepare("insert into bindings values(?,?,?,?)").run(hash(row[0]),hash(row[1]),row[2],row[3]);
 assert.equal(db.prepare("select capture_digest=proof_digest and site=sealed_site as ok from bindings").get().ok,row[4]);
}
console.log("independent SHA-256/SQLite wrong-capture and wrong-site controls passed");

module.exports = { original, output, watcherPlan };
