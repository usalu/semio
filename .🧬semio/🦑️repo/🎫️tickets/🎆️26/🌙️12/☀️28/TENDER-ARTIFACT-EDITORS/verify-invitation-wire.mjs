import {resolve,join} from "node:path";
import {readFile,writeFile,mkdir,readdir} from "node:fs/promises";
import {execFileSync} from "node:child_process";
import assert from "node:assert/strict";
import {createRequire} from "node:module";
const {unzipSync,zipSync}=createRequire(resolve("build.mjs"))("fflate");
const {T}=process.env;
const {decode,encode}=await import(resolve("exchange.ts"));
const {invitations}=await import(resolve("model.ts"));
const fixture=JSON.parse(await readFile(resolve("🧪️tests/invitation-json.json")));
const [bill]=await decode(Buffer.from(JSON.stringify(fixture.document)),"source.tendering");
const g=join(T,"🗑️generated"),deps=join(g,"native-hub/debug/deps");
const libraries=await readdir(deps);
for(const [profile,format,ext] of [["gaeb","x83","x83"],["onorm","onormRequest","onlv"],["sia","sia","crbx"]]){
  const dir=join(g,"bridge-"+profile);
  await mkdir(dir,{recursive:true});
  const binary=join(dir,process.platform==="win32"?"verify.exe":"verify");
  const lib=libraries.find(s=>s.startsWith("libsemio_tender_"+profile+"-")&&s.endsWith(".rlib"));
  let failure;
  for(const artifact of libraries.filter(s=>/^libsemio_tendering-.*\.rlib$/.test(s))){
    try {
      execFileSync("rustc",["--edition=2021",join(T,"verify-invitation-wire.rs"),"--cfg",profile,"-L","dependency="+deps,"--extern","profile="+join(deps,lib),"--extern","semio_tendering="+join(deps,artifact),"-o",binary],{stdio:"pipe"});
      failure=undefined;break;
    } catch(e){failure=e}
  }
  if(failure) throw failure;
  await writeFile(join(dir,"request.tendering"),encode(bill,"tendering",false));
  await writeFile(join(dir,"browser"),encode(bill,format,false));
  if(profile==="sia"){
    const input=unzipSync(await readFile(join(dir,"browser")));
    const text=new TextDecoder().decode(input["SIAFILE.e1s"]);
    const native=await readFile(join(dir,"request.tendering"));
    for (const [name,status,cents] of [["A","A",0],["F","F",0],["positive","A",125]]) {
      const altered=text.split("\r\n").map(row=>row.startsWith("G")&&row[41]==="6"?row.slice(0,60)+status+"+"+String(cents).padStart(12,"0")+row.slice(74):row).join("\r\n");
      const bytes=zipSync({"SIAFILE.e1s":Buffer.from(altered),"semio/tendering.json":native});
      const [reply]=await decode(bytes,"reply.crbx");
      assert.equal(invitations.has(reply),false);
      assert.deepEqual(reply,{...bill,items:[{...bill.items[0],price:cents/100}]});
      await writeFile(join(dir,name),bytes);
    }
  }
  execFileSync(binary,[dir]);
  const [returned,detected]=await decode(await readFile(join(dir,"native")),"reply."+ext);
  assert.equal(detected,format);
  assert.ok(invitations.has(returned));
  assert.deepEqual(returned,bill);
  assert.deepEqual(JSON.parse(encode(returned,"tendering",false)),fixture.document);
  console.log("Browser -> Rust -> browser passed",format);
}
