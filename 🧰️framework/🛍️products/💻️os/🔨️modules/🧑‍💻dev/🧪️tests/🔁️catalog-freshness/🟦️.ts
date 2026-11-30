import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {catalogFilesCurrentV1,publishCatalogFilesV1,renderCatalogFiles} from "../../../🔌️plugin/📇️registry/📽️projection/🟦️.ts";
import {CATALOG_RECEIPT_FILE,catalogReceiptCurrentV1,recordingCatalogViewV1,writeCatalogReceiptV1} from "../../../🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts";
import {TAXONOMY} from "../../../🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import {registryCatalogInputView} from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";
import {parseCatalogContributionV1,parseCatalogPublicationV1} from "../../../🔌️plugin/📇️registry/📣️publication/🟦️.ts";
const workspace=resolve(import.meta.dir,"../../../../../../..");
const digest=(dir:string)=>{const hash=createHash("sha256");const visit=(directory:string,prefix:string)=>{for(const entry of readdirSync(directory,{withFileTypes:true}).sort((a,b)=>a.name<b.name?-1:1)){const path=prefix+entry.name;if(entry.isDirectory())visit(join(directory,entry.name),path+"/");else hash.update(path).update("\0").update(readFileSync(join(directory,entry.name))).update("\0");}};visit(dir,"");return hash.digest("hex");};

test("a published catalog is current exactly when its bytes and file set equal the rendered files",()=>{
 const dir=mkdtempSync(join(tmpdir(),"cf-"));
 try{
  const files={"a.json":"{}\n","sub/b.json":"[1]\n"};
  expect(catalogFilesCurrentV1(join(dir,"absent"),files)).toBe(false);
  publishCatalogFilesV1(dir,files);
  expect(catalogFilesCurrentV1(dir,files)).toBe(true);
  expect(digest(dir)).toBe(createHash("sha256").update("a.json\0{}\n\0sub/b.json\0[1]\n\0").digest("hex"));
  expect(catalogFilesCurrentV1(dir,{...files,"a.json":"{ }\n"})).toBe(false);
  expect(catalogFilesCurrentV1(dir,{...files,"c.json":"1"})).toBe(false);
  writeFileSync(join(dir,"extra.json"),"x");
  expect(catalogFilesCurrentV1(dir,files)).toBe(false);
  publishCatalogFilesV1(dir,files);
  expect(catalogFilesCurrentV1(dir,files)).toBe(true);
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("a catalog rendered before the cad playground rows declared their engines is stale",()=>{
 const publication=parseCatalogPublicationV1({version:1,ownerRoot:"✏️s",outputRoot:"✏️s/🧑‍💻dev/🧩️catalog/🤖️generated",contributions:[parseCatalogContributionV1({ownerRoot:"✏️s",packageRoots:["✏️s/🔌️plugins"]}),parseCatalogContributionV1(JSON.parse(readFileSync(join(workspace,"🌎️hub/📇️catalog/🔣️.json"),"utf8")))]});
 const {files}=renderCatalogFiles(workspace,undefined,"exclude",publication);
 const rows=JSON.parse(files["🎠️playgrounds.json"]!) as {variant:string;engines:string[]}[];
 for(const variant of ["cad","koordinator"])expect(rows.find(row=>row.variant===variant)?.engines.length,variant).toBe(2);
 const old={...files,"🎠️playgrounds.json":JSON.stringify(rows.map(row=>row.variant==="cad"||row.variant==="koordinator"?{...row,engines:[]}:row),null,2)+"\n"};
 const dir=mkdtempSync(join(tmpdir(),"cf-"));
 try{publishCatalogFilesV1(dir,old);expect(catalogFilesCurrentV1(dir,files)).toBe(false);publishCatalogFilesV1(dir,files);expect(catalogFilesCurrentV1(dir,files)).toBe(true);}finally{rmSync(dir,{recursive:true,force:true});}
},120000);

test("the content-keyed receipt holds exactly while inputs, generator and outputs are the ones recorded, and agrees with a full render",()=>{
 const publication=parseCatalogPublicationV1({version:1,ownerRoot:"✏️s",outputRoot:"✏️s/🧑‍💻dev/🧩️catalog/🤖️generated",contributions:[parseCatalogContributionV1({ownerRoot:"✏️s",packageRoots:["✏️s/🔌️plugins"]}),parseCatalogContributionV1(JSON.parse(readFileSync(join(workspace,"🌎️hub/📇️catalog/🔣️.json"),"utf8")))]});
 const dir=mkdtempSync(join(tmpdir(),"cr-"));
 try{
  const recording=recordingCatalogViewV1(registryCatalogInputView(workspace,TAXONOMY),workspace);
  const t0=performance.now(),{files}=renderCatalogFiles(workspace,recording.view,"exclude",publication),render=performance.now()-t0;
  publishCatalogFilesV1(dir,files);writeCatalogReceiptV1(workspace,dir,recording.observations());
  const t1=performance.now(),current=catalogReceiptCurrentV1(workspace,dir,registryCatalogInputView(workspace,TAXONOMY)),verify=performance.now()-t1;
  expect(current).toBe(true);
  expect(catalogFilesCurrentV1(dir,files)).toBe(true);
  expect(verify).toBeLessThan(render);
  const cad="🌎️hub/🧩️compositions/📐️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml",inner=registryCatalogInputView(workspace,TAXONOMY);
  const edited={...inner,readText:(path:string)=>path===cad?inner.readText(path).replace(/^engines = .*$/gmu,""):inner.readText(path),readBytes:(path:string)=>path===cad?Buffer.from(inner.readText(path).replace(/^engines = .*$/gmu,"")):inner.readBytes(path)};
  expect(catalogReceiptCurrentV1(workspace,dir,edited)).toBe(false);
  const {files:editedFiles}=renderCatalogFiles(workspace,edited,"exclude",publication);
  expect(catalogFilesCurrentV1(dir,editedFiles)).toBe(false);
  const playgrounds=join(dir,"🎠️playgrounds.json");writeFileSync(playgrounds,readFileSync(playgrounds,"utf8")+" ");
  expect(catalogReceiptCurrentV1(workspace,dir,registryCatalogInputView(workspace,TAXONOMY))).toBe(false);
  expect(catalogFilesCurrentV1(dir,files)).toBe(false);
  writeFileSync(playgrounds,files["🎠️playgrounds.json"]!);
  expect(catalogReceiptCurrentV1(workspace,dir,registryCatalogInputView(workspace,TAXONOMY))).toBe(true);
  rmSync(join(dir,CATALOG_RECEIPT_FILE));
  expect(catalogReceiptCurrentV1(workspace,dir,registryCatalogInputView(workspace,TAXONOMY))).toBe(false);
 }finally{rmSync(dir,{recursive:true,force:true});}
},180000);
