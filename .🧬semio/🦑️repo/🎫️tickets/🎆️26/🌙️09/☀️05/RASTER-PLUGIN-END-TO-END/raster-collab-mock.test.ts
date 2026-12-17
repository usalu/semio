import {test,expect} from "bun:test";
import {EventEmitter} from "node:events";
import sharp from "sharp";
import {rasterPageSession,trackRasterDocumentSocket} from "./raster-collab-pages.ts";
import {executeRasterScenario,type Client,type Edit,type Session} from "./raster-two-client-plan.ts";

test("document socket witness excludes other scopes and observes reconnect",()=>{
 const page=new EventEmitter(),monitor=trackRasterDocumentSocket(page as never);
 const socket=(url:string)=>{const ws=new EventEmitter() as EventEmitter&{url():string};ws.url=()=>url;page.emit("websocket",ws);return ws};
 const other=socket("http://127.0.0.1/scopes/else%2Fdoc/document/ws");other.emit("framereceived",{payload:Buffer.from([0,3])});
 const one=socket("http://127.0.0.1/scopes/space%2Fdoc/document/ws");one.emit("framereceived",{payload:Buffer.from([0,3])});
 monitor.bind("space","doc");expect(monitor.connected).toBe(true);expect(monitor.commands).toBe(1);
 one.emit("close");expect(monitor.connected).toBe(false);
 const two=socket("http://127.0.0.1/scopes/space%2Fdoc/document/ws");two.emit("framereceived",{payload:Buffer.from([0,3])});
 expect(monitor.connected).toBe(true);expect(monitor.commands).toBe(2);two.emit("close");
});

test("relay cut waits for the selected exact document socket to close",async()=>{
 const pages=[new EventEmitter(),new EventEmitter()];
 const monitors=pages.map(page=>trackRasterDocumentSocket(page as never));
 const sockets=pages.map((page,index)=>{const ws=new EventEmitter() as EventEmitter&{url():string};ws.url=()=>"http://127.0.0.1/scopes/space%2Fdoc/document/ws";page.emit("websocket",ws);monitors[index]!.bind("space","doc");return ws;});
 let cut=0;const relays=[{url:"",cut(){throw Error("wrong relay")},async close(){}},{url:"",cut(ms:number){cut=ms;sockets[1]!.emit("close");},async close(){}}];
 const session=rasterPageSession(pages as never,relays as never,"space","doc",monitors as never);
 await session.cutClient(2,15000);expect(cut).toBe(15000);expect((await session.identity(1)).connected).toBe(true);expect((await session.identity(2)).connected).toBe(false);
});

test("scenario exercises disconnected local edit and frame-backed convergence",async()=>{
 let offline=false,source=Buffer.alloc(32*32*4),one:Edit[]=[],two:Edit[]=[],c1=0,c2=0,cut=0;
 const pixel=(edits:Edit[])=>{const out=Buffer.alloc(512*512*4);for(let y=0;y<32;y++)source.copy(out,((240+y)*512+240)*4,y*128,(y+1)*128);for(const edit of edits)for(let y=edit.y;y<edit.y+edit.height;y++)for(let x=edit.x;x<edit.x+edit.width;x++)out.set(edit.rgba,((240+y)*512+240+x)*4);return out;};
 const session:Session={
  async identity(client){return{spaceId:"test-space",documentId:"test-document",connected:client===1||!offline}},
  async importPng(_client,bytes){source=await sharp(bytes).ensureAlpha().raw().toBuffer();},
  async fillRectangle(client,edit){if(client===1){one.push(edit);two.push(edit);c2++;}else{expect(offline).toBe(true);two.push(edit);}},
  async exportPng(client:Client){return sharp(pixel(client===1?one:two),{raw:{width:512,height:512,channels:4}}).png().toBuffer();},
  async cutClient(client,ms){expect(client).toBe(2);offline=true;cut=ms;},
  async waitConnected(client){expect(client).toBe(2);expect(offline).toBe(true);offline=false;one=[...two];c1++;},
  async receivedDocumentCommands(client,id){expect(id).toBe("test-document");return client===1?c1:c2;},
  async close(){},
 };
 await executeRasterScenario(session);expect(cut).toBe(15000);expect(one).toEqual(two);
});
