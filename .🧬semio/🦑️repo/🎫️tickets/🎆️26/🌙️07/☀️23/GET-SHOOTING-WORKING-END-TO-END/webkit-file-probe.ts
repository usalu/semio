import {webkit} from "playwright";
import {strict as assert} from "node:assert";
import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";

const [model]=process.argv.slice(2);
if(!model)throw Error("Expected a GLB fixture");
const expected=createHash("sha256").update(await readFile(model)).digest("hex");
const browser=await webkit.launch({headless:true});
try{
 const page=await browser.newPage();
 await page.setContent("<button>Choose</button>");
 await page.evaluate(()=>{
  (window as any).result=new Promise((resolve,reject)=>{
   document.querySelector("button")!.onclick=()=>{
    const input=document.createElement("input");input.type="file";input.accept=".glb";
    input.onchange=()=>{
     const file=input.files?.[0];input.remove();
     if(!file){reject(Error("No selected file"));return}
     const read=new Promise<ArrayBuffer>((done,fail)=>{const reader=new FileReader();reader.onload=()=>done(reader.result as ArrayBuffer);reader.onerror=()=>fail(reader.error);reader.readAsArrayBuffer(file.slice(0,file.size))});
     Promise.all([file.arrayBuffer(),read]).then(([a,b])=>{
      resolve({name:file.name,size:file.size,arrayBuffer:Array.from(new Uint8Array(a)),fileReader:Array.from(new Uint8Array(b))});
     },reject);
    };
    input.click();
   };
  });
 });
 const chooser=page.waitForEvent("filechooser");await page.getByRole("button",{name:"Choose"}).click();await (await chooser).setFiles(model);
 const result=await page.evaluate(()=>Promise.race([(window as any).result,new Promise((_,reject)=>setTimeout(()=>reject(Error("Read timed out")),10000))])) as {name:string;size:number;arrayBuffer:number[];fileReader:number[]};
 const digest=(bytes:number[])=>createHash("sha256").update(Uint8Array.from(bytes)).digest("hex");
 assert.equal(result.size,86112);assert.equal(digest(result.arrayBuffer),expected);assert.equal(digest(result.fileReader),expected);
 console.log(JSON.stringify({name:result.name,size:result.size,sha256:expected}));
}finally{await browser.close()}
