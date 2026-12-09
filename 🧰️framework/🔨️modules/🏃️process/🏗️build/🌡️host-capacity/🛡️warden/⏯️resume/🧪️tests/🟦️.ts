/** ⏯️ Contract: the warden's hold on a process is read from its suspension journal, only a live warden's journal counts, and holds are counted per reason.
 * @see ../🟦️.ts
 * @see ../../🔁️loop/🟦️.ts `hostWardenHoldsProcessV1` */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {hostWardenHoldsProcessV1} from "../../🔁️loop/🟦️.ts";
import {createProcessHoldsV1} from "../🟦️.ts";

const journal=(directory:string,owner:number,start:string,entries:unknown[])=>{mkdirSync(join(directory,"suspensions"),{recursive:true});writeFileSync(join(directory,"suspensions",`${owner}.json`),JSON.stringify({version:1,pid:owner,start,atMs:1,entries}));};

test("a process is held when a live warden's journal records it as root or member, and not when that warden is dead or its pid was reused",()=>{
 const directory=mkdtempSync(join(tmpdir(),"warden-holds-"));
 try{
  journal(directory,100,"s100",[{id:"a",pid:10,start:"x",kind:"k",sinceMs:1,members:[{pid:11,start:"y"}]}]);
  const live=(pid:number)=>pid===100,startOf=()=>"s100";
  expect(hostWardenHoldsProcessV1(10,{directory,alive:live,startOf})).toBe(true);
  expect(hostWardenHoldsProcessV1(11,{directory,alive:live,startOf})).toBe(true);
  expect(hostWardenHoldsProcessV1(12,{directory,alive:live,startOf})).toBe(false);
  expect(hostWardenHoldsProcessV1(10,{directory,alive:()=>false,startOf}),"a dead warden holds nothing").toBe(false);
  expect(hostWardenHoldsProcessV1(10,{directory,alive:live,startOf:()=>"other"}),"a reused warden pid holds nothing").toBe(false);
  expect(hostWardenHoldsProcessV1(10,{directory:join(directory,"none")})).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("holds are counted per reason, stop once, and continue only when the last own hold and the warden's are gone",()=>{
 const sent:string[]=[];let warden=false;
 const holds=createProcessHoldsV1({stop:()=>sent.push("stop"),resume:()=>sent.push("resume"),foreign:()=>warden});
 holds.hold("a");holds.hold("b");expect(sent).toEqual(["stop"]);expect(holds.held()).toEqual(["a","b"]);
 expect(holds.lift("a")).toBe("own");expect(holds.lift("b")).toBe("resumed");expect(sent).toEqual(["stop","resume"]);
 warden=true;holds.hold("a");expect(holds.lift("a")).toBe("warden");expect(sent).toEqual(["stop","resume","stop"]);
 warden=false;expect(holds.reconcile()).toBe("resumed");expect(sent.at(-1)).toBe("resume");
});
