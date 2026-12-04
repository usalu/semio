import {join} from "node:path";
import {readdir,readFile,writeFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
const root=process.cwd(),exe=process.argv[2],rounds=Number(process.argv[3]??3),all=process.argv[4]==="all";
const dir="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const sealed=await import(pathToFileURL(join(root,dir,"🏛️sealed/🟦️.ts")).href);
const readers=await import(pathToFileURL(join(root,dir,"🚢️fleet-status/📥️readers/🟦️.ts")).href);
if(process.env.SEMIO_SEALED_VECTOR!==undefined){
 const store=sealed.sealedStoreDirectoryV1(root),trees=[],keys=[];
 for(const name of (await readdir(store)).sort()){
  const pointer=sealed.sealedPointerOfV1(JSON.parse(await readFile(join(store,name,"current.json"),"utf8").catch(()=>"null")));
  if(pointer===undefined)continue;
  const entry=sealed.sealedEntryOfV1(root,pointer.entry),current=sealed.readSealedPointerV1(entry);
  if(current===undefined)continue;
  const tree=sealed.readSealedReceiptV1(entry,current.digest)?.tree;
  if(tree){trees.push(tree);keys.push(name);}
 }
 const stampedFiles=sealed.sealedManagerStampedFilesV1();
 await writeFile(process.env.SEMIO_SEALED_VECTOR,JSON.stringify({trees,stampedFiles}));
 console.log(JSON.stringify({trees:trees.map((tree,index)=>[keys[index],Object.values(tree).map(rows=>rows.length),Object.values(tree).flat().map(x=>typeof x==="string"?x:x[0]).filter(path=>path!==""&&(path.length>256||/[\\:\x00]/u.test(path)||path.split("/").some(part=>!part||part==="."||part==="..")))]),stampedFiles}));
}
for(let round=0;round<rounds;round++){
 for(const mode of ["typescript","native"]){
  const environment={...process.env,SEMIO_FLEET_NATIVE_READER:exe};
  const implementations={...readers.FLEET_READERS_V1,sealed:context=>readers.readFleetSealedV1({...context,environment:mode==="native"?environment:{...environment,SEMIO_FLEET_NATIVE_READER:undefined}})};
  const started=performance.now(),context={root,environment,language:"en",now:Date.now};
  let expected=started+20,maximumLate=0;
  const pulse=setInterval(()=>{const at=performance.now();maximumLate=Math.max(maximumLate,at-expected);expected=at+20;},20);
  const report=await readers.collectFleetFactsV1(context,implementations,5000,all?undefined:["sealed"]);
  const ms=Math.round(performance.now()-started);
  await new Promise(resolve=>setTimeout(resolve,25));
  clearInterval(pulse);
  console.log(JSON.stringify({mode,ms,maximumLate:Math.round(maximumLate),sources:report.sources,entries:report.sealed?.entries.map(({entry,fresh,changed})=>({entry,fresh,changed}))}));
 }
}
