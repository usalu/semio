import React from "react";
import {createRoot, type Root} from "react-dom/client";
import {DocumentLibraryV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🟦️.tsx";
import {createBrowserStoreV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import {openIndexedRecordStoreV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";
import {browserLibraryV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts";

const database = "gallery-custody-" + new URL(location.href).searchParams.get("test");
const store = await createBrowserStoreV1(await openIndexedRecordStoreV1(indexedDB,database),{channel:new BroadcastChannel(database)});
const blobs = {get:async()=>undefined,pin:async()=>{},hold:async()=>[],acknowledge:async()=>({})};
const library = browserLibraryV1(store,blobs);
let root:Root|null = null, reads=0;
const revoked:Array<{url:string;stillShown:boolean}>=[];
const originalRevoke=URL.revokeObjectURL.bind(URL);
URL.revokeObjectURL=(url:string)=>{revoked.push({url,stillShown:[...document.querySelectorAll("img")].some(image=>image.getAttribute("src")===url)});originalRevoke(url);};
const tracked={...library,thumbnailHead:async(id:string)=>{const picture=await library.thumbnailHead(id);reads++;return picture;}};
const png=new Uint8Array(await (await fetch("/scene.png")).arrayBuffer());
for(const id of ["scene-a","scene-b"]){
 if(await store.entry(id)===undefined){
  await store.create(id,id,"drawing");
  const written=await store.write(id,new TextEncoder().encode("archive:"+id),null);
  if(!written.ok)throw Error("seed failed");
  const saved=await store.savedSnapshot(id);if(!saved||!await store.setThumbnailForHead(id,saved.head,png))throw Error("thumbnail seed failed");
 }
}
function mount(){
 if(root)throw Error("already mounted");root=createRoot(document.getElementById("root")!);
 root.render(<DocumentLibraryV1 library={tracked} locale="en" activeId={null} open={async()=>{}} create={async()=>{}} duplicate={async()=>""}/>);
}
function unmount(){root?.unmount();root=null;}
Object.assign(window,{gallery:{mount,unmount,reads:()=>reads,revoked:()=>revoked,
 original:async(id:string)=>{const saved=await store.savedSnapshot(id);const thumbnail=await store.thumbnailHead(id);return {saved,thumbnail};},
 same:async(id:string)=>{const saved=await store.savedSnapshot(id);if(!saved)throw Error("missing");return store.write(id,saved.bytes,saved.head.revision);},
 advance:async(id:string)=>{const saved=await store.savedSnapshot(id);if(!saved)throw Error("missing");return store.write(id,new TextEncoder().encode("new:"+id),saved.head.revision);},
}});
