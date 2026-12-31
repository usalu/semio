const assert=require("node:assert/strict");
async function main(){
 const ui="🧰️framework/🔨️modules/🖱️ui",os="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
 const bundle=await require("esbuild").build({stdin:{resolveDir:process.cwd(),loader:"tsx",contents:`
 import React from "react";import {createRoot} from "react-dom/client";
 import {FileAnswerField} from "./${os}/🗣️Interpreter/📎️file-answer/🟦️.tsx";
 import {ShellScopeProvider,createShellScope} from "./${ui}/🧱️elements/🐚️ShellScope/🟦️.tsx";
 import {createMemoryStoragePort} from "./${ui}/🔨️modules/🗄️storage-port/🟦️.ts";
 const scope=createShellScope({storage:createMemoryStoragePort(),initialLocale:window.testLocale});scope.rootRef.current=document.body;scope.portalLayerRef.current=document.querySelector("aside");
 createRoot(document.querySelector("main")).render(<ShellScopeProvider scope={scope}><FileAnswerField id="file" value="" label="File" disabled={false} send={()=>new Promise(()=>{})}/></ShellScopeProvider>);
 `},plugins:[{name:"field-test-ports",setup(build){
 build.onResolve({filter:/.*/},args=>{
  if(!args.importer.endsWith("/📎️file-answer/🟦️.tsx"))return;
  if(args.path==="./🟦️.ts")return {path:"transfer",namespace:"test"};
  if(args.path.includes("📥️downloads-and-file-requests"))return {path:"extent",namespace:"test"};
  if(args.path.includes("⚡️action-dispatch"))return {path:"icon",namespace:"test"};
 });
 build.onLoad({filter:/.*/,namespace:"test"},args=>({loader:"js",contents:{
 transfer:'export const FILE_ANSWER_CLEAR_V1={};export const fileAnswerMaximumBytesV1=()=>1024;export async function sendFileAnswerV1(file,control){await control.send({});return control.signal.aborted?"cancelled":"added"}',
 extent:'export const byteExtentTextV1=()=>"1 KB"',
 icon:'export const resolveControlIconNode=()=>null'
 }[args.path]}));
}}],loader:{".css":"empty"},format:"esm",bundle:true,jsx:"automatic",write:false,define:{"process.env.NODE_ENV":'"production"'},logLevel:"silent"});
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 try{for(const [locale,expected,cancel] of [["en","Cancelling upload of “model.png”…","Cancel upload"],["de","Übertragung von „model.png“ wird abgebrochen…","Übertragung abbrechen"]]){
 const page=await browser.newPage(),errors=[];page.on("pageerror",e=>errors.push(e.message));
 await page.setContent('<!doctype html><html><body class="semio-scope"><main></main><aside></aside></body></html>');await page.evaluate(l=>window.testLocale=l,locale);await page.addScriptTag({type:"module",content:bundle.outputFiles[0].text});
 await page.locator('input[type="file"]').setInputFiles({name:"model.png",mimeType:"image/png",buffer:Buffer.from("abc")});
 await page.locator("progress").waitFor({state:"visible"});await page.getByRole("button",{name:cancel}).click();
 await page.getByRole("status").getByText(expected,{exact:true}).waitFor({state:"visible"}).catch(async e=>{if(await page.getByRole("status").innerText()!==expected)throw e});
 assert.equal(await page.getByRole("status").getAttribute("aria-live"),"polite");assert.equal(await page.getByRole("status").innerText(),expected);assert.deepEqual(errors,[]);
 console.log(JSON.stringify({locale,status:expected}));await page.close();
 }}finally{await browser.close()}}
main().catch(e=>{console.error(e);process.exitCode=1});
