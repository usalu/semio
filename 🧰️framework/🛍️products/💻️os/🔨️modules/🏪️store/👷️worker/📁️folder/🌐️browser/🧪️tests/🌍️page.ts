import {browserDocumentKeyV1,browserFolderV1} from "../🟦️.ts";
import {indexedDbDocumentRecordsV1} from "../🗄️indexed-db/🟦️.ts";
import {installStaticRoutesV1} from "../../../../../🧑‍💻dev/🚚️distribution/🌐️static-site/🛰️routes/🟦️.ts";

const records=indexedDbDocumentRecordsV1(indexedDB);
const folder=browserFolderV1({records,locks:navigator.locks,channel:{post(){},listen(){return ()=>{};}},now:()=>1});
const url=`/semio-backbone?uri=${encodeURIComponent("folder:///@browser/os/autosave")}&documentId=doc`;
Object.assign(globalThis,{folderFixture:{async write(){const response=await folder.request(url,{method:"PUT",body:Uint8Array.of(1,2,3).buffer},"client");return response.status;},async read(){const response=await folder.request(url,undefined,"client");return {status:response.status,bytes:[...new Uint8Array(await response.arrayBuffer())]};},close(){folder.release(browserDocumentKeyV1("/@browser/os/autosave","doc"));},async publication(){
 const path="/@browser/os/publication",id="proof",signal=new AbortController().signal;
 const receipt=await folder.admitFresh(path,id,Uint8Array.of(7,8),signal,async()=>{},"catalog");
 if(!receipt?.head.generation)throw new Error("publication admission failed");
 const before=[];for await(const head of folder.pendingPublications(path,signal))before.push(head.documentId);
 let calls=0;const publish=async()=>{calls++;return true;};
 const first=await folder.publishPending(path,id,receipt.head.generation,publish,signal);
 const repeated=await folder.publishPending(path,id,receipt.head.generation,publish,signal);
 const foreign=await folder.publishPending(path,id,"other",publish,signal);
 const after=[];for await(const head of folder.pendingPublications(path,signal))after.push(head.documentId);
 return {before,first,repeated,foreign,calls,after,state:(await records.head(receipt.head.key))?.publicationState};
},async staticRoute(){
 installStaticRoutesV1({version:1,files:[],entries:[]});
 const name=typeof document==="undefined"?"worker":"page",path=`/semio-backbone?uri=folder%3A%2F%2F%2Fsemio%2Fos&documentId=${name}`,body=Uint8Array.of(0,255,128,10,13,195,40);
 const write=await fetch(path,{method:"PUT",body}),error=write.ok?"":await write.text(),read=await fetch(path);
 const reserve=await fetch(path.replace("?","/canonical-bootstrap/reserve?"),{method:"POST"}),owner=await reserve.json(),headers={"x-semio-canonical-bootstrap-epoch":String(owner.epoch),authorization:`SemioFolderBootstrap ${owner.capability}`};
 const stage=await fetch(path.replace("?","/canonical-bootstrap/stage?"),{method:"PUT",headers,body}),hidden=await fetch(path),publish=await fetch(path.replace("?","/canonical-bootstrap/publish?"),{method:"POST",headers}),published=await fetch(path);
 const put=await fetch(`/semio-blob?hash=${name}&mediaType=application%2Foctet-stream`,{method:"PUT",body}),get=await fetch(`/semio-blob/${name}`);
 return {write:write.status,error,read:read.status,bytes:[...new Uint8Array(await read.arrayBuffer())],contentType:read.headers.get("content-type"),cache:read.headers.get("cache-control"),reserve:reserve.status,stage:stage.status,hidden:hidden.status,publish:publish.status,published:[...new Uint8Array(await published.arrayBuffer())],put:put.status,blobType:get.headers.get("content-type"),blob:[...new Uint8Array(await get.arrayBuffer())]};
},async staticReload(){installStaticRoutesV1({version:1,files:[],entries:[]});const read=await fetch("/semio-backbone?uri=folder%3A%2F%2F%2Fsemio%2Fos&documentId=page"),blob=await fetch("/semio-blob/page");return {status:read.status,bytes:[...new Uint8Array(await read.arrayBuffer())],blob:[...new Uint8Array(await blob.arrayBuffer())]};}}});
