import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
import sharp from "sharp";

export type Client = 1 | 2;
export type Edit = {client:Client;x:number;y:number;width:number;height:number;rgba:number[]};
type Scenario = {version:1;catalogPackages:string[];artifactKind:"2d.raster";canvas:{width:number;height:number};source:{width:number;height:number;rgba:number[]};edits:[Edit,Edit];outageMs:number};
export type Session = {
  identity(client:Client):Promise<{spaceId:string;documentId:string;connected:boolean}>;
  importPng(client:Client,bytes:Buffer):Promise<void>;
  fillRectangle(client:Client,edit:Edit):Promise<void>;
  exportPng(client:Client):Promise<Buffer>;
  cutClient(client:Client,ms:number):Promise<void>;
  waitConnected(client:Client):Promise<void>;
  receivedDocumentCommands(client:Client,documentId:string):Promise<number>;
  close():Promise<void>;
};
export type Adapter = { start(config:{catalogPackages:string[];artifactKind:string}):Promise<{session:Session;ownedFreshHub:boolean;ownedFreshData:boolean;createdLocalAccounts:boolean;createdFreshSpace:boolean}> };

const read=async(name:string)=>JSON.parse(await readFile(new URL(name,import.meta.url),"utf8"));
const schema=await read("./raster-two-client.schema.json");
const fixture=await read("./raster-two-client.fixture.json") as Scenario;
const valid=new Ajv({strict:true}).compile(schema);
assert(valid(fixture),JSON.stringify(valid.errors));
assert.deepEqual(fixture.edits.map(edit=>edit.client),[1,2]);
const inside=(edit:Edit)=>edit.x+edit.width<=fixture.source.width&&edit.y+edit.height<=fixture.source.height;
assert(fixture.edits.every(inside),"edits must fit within source");
const [first,second]=fixture.edits;
assert(first.x+first.width<=second.x||second.x+second.width<=first.x||first.y+first.height<=second.y||second.y+second.height<=first.y,"edits must be disjoint");
const source=Buffer.alloc(fixture.source.width*fixture.source.height*4);
for(let i=0;i<source.length;i+=4)source.set(fixture.source.rgba,i);
const png=await sharp(source,{raw:{width:fixture.source.width,height:fixture.source.height,channels:4}}).png().toBuffer();
assert.deepEqual(await sharp(png).ensureAlpha().raw().toBuffer(),source,"Sharp source round trip");
const expected=(edits:Edit[])=>{
 const out=Buffer.alloc(fixture.canvas.width*fixture.canvas.height*4);
 const left=(fixture.canvas.width-fixture.source.width)/2,top=(fixture.canvas.height-fixture.source.height)/2;
 assert(Number.isInteger(left)&&Number.isInteger(top));
 for(let y=0;y<fixture.source.height;y++)source.copy(out,((top+y)*fixture.canvas.width+left)*4,y*fixture.source.width*4,(y+1)*fixture.source.width*4);
 for(const edit of edits)for(let y=edit.y;y<edit.y+edit.height;y++)for(let x=edit.x;x<edit.x+edit.width;x++)out.set(edit.rgba,((top+y)*fixture.canvas.width+left+x)*4);
 return out;
};
const compare=async(bytes:Buffer,edits:Edit[])=>{
 const {data,info}=await sharp(bytes).ensureAlpha().raw().toBuffer({resolveWithObject:true});
 assert.equal(info.width,fixture.canvas.width);assert.equal(info.height,fixture.canvas.height);
 assert.deepEqual(data,expected(edits));
};
export async function executeRasterScenario(session:Session):Promise<void>{
  const awaitImage=async(client:Client,edits:Edit[])=>{const deadline=Date.now()+120_000;let last:unknown;while(Date.now()<deadline){try{await compare(await session.exportPng(client),edits);return;}catch(error){last=error;}await new Promise(resolve=>setTimeout(resolve,250));}throw last??Error("Timed out waiting for expected image");};
  const [a,b]=await Promise.all([session.identity(1),session.identity(2)]);
  assert(a.connected&&b.connected&&a.spaceId&&a.documentId);
  assert.equal(a.spaceId,b.spaceId);assert.equal(a.documentId,b.documentId);
  await session.importPng(1,png);
  await awaitImage(1,[]);await awaitImage(2,[]);
  let received=await session.receivedDocumentCommands(2,a.documentId);
  await session.fillRectangle(1,first);
  await awaitImage(1,[first]);
  await awaitImage(2,[first]);
  assert((await session.receivedDocumentCommands(2,a.documentId))>received,"Remote edit must arrive as a document command");
  await session.cutClient(2,fixture.outageMs);
  assert(!(await session.identity(2)).connected,"Relay cut must disconnect the second client");
  await session.fillRectangle(2,second);
  assert(!(await session.identity(2)).connected,"Inconclusive: relay cut ended before the local edit completed");
  await awaitImage(2,[first,second]);
  assert(!(await session.identity(2)).connected,"Inconclusive: relay cut ended before the reconnect baseline");
  received=await session.receivedDocumentCommands(1,a.documentId);
  await session.waitConnected(2);
  await awaitImage(1,[first,second]);await awaitImage(2,[first,second]);
  assert((await session.receivedDocumentCommands(1,a.documentId))>received,"Offline edit must arrive as a document command after reconnect");
  console.log("Isolated two-client Raster reconnect and complete RGBA convergence passed.");
}

if(import.meta.main){
 if(process.argv[2]==="--validate"){
  await compare(await sharp(expected(fixture.edits),{raw:{...fixture.canvas,channels:4}}).png().toBuffer(),fixture.edits);
  console.log("Scenario schema, disjoint edits and Sharp pixel oracle verified; no hub or browser launched.");
 }else{
  assert(process.argv[2],"Pass an owned local harness adapter module, or --validate");
  const module=await import(pathToFileURL(resolve(process.argv[2])).href);
  const adapter:Adapter=module.default;
  assert(adapter&&typeof adapter.start==="function","Adapter must expose default start()");
  const owned=await adapter.start({catalogPackages:fixture.catalogPackages,artifactKind:fixture.artifactKind});
  try{
   assert(owned.ownedFreshHub&&owned.ownedFreshData&&owned.createdLocalAccounts&&owned.createdFreshSpace,"A new local hub, data root, local accounts and space are required");
   await executeRasterScenario(owned.session);
  }finally{await owned.session.close();}
 }
}
