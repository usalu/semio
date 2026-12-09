/** 🧪️ Contract: a server says its 507 and 503 refusals in the log: the first at once, then one summed line per window, never one line per request. */
import {expect,test} from "bun:test";
import {createRemoteCacheRefusalLogV1} from "../🟦️.ts";

const rig=(intervalMilliseconds=60_000)=>{let clock=1_000_000;const lines:string[]=[];const log=createRemoteCacheRefusalLogV1({report:line=>lines.push(line),intervalMilliseconds,now:()=>clock});return{lines,log,advance:(ms:number)=>{clock+=ms;}};};

test("the first refusal is reported at once, the burst after it is summed into one line per window",()=>{
 const test=rig();
 test.log.record("capacity","volume 96 % full");
 expect(test.lines.length).toBe(1);expect(test.lines[0]).toContain("refused 1 write(s) with 507");expect(test.lines[0]).toContain("volume 96 % full");
 for(let index=0;index<999;index++){test.advance(10);test.log.record("capacity","volume 96 % full");}
 expect(test.lines.length,"nine seconds of 999 refusals add nothing").toBe(1);
 test.advance(60_000);test.log.record("capacity","volume 95 % full");
 expect(test.lines.length).toBe(2);expect(test.lines[1]).toContain("refused 1000 write(s) with 507");expect(test.lines[1]).toContain("(1001 since start)");expect(test.lines[1]).toContain("95 % full");
 expect(test.log.total("capacity")).toBe(1001);
});

test("every line says it in English and in German, and busy refusals are counted apart from capacity ones",()=>{
 const test=rig();
 test.log.record("busy");test.log.record("capacity","x");
 expect(test.lines.length).toBe(2);
 expect(test.lines[0]).toContain("503 busy");expect(test.lines[0]).toContain(" / ");expect(test.lines[0]).toContain("ausgelastet");
 expect(test.lines[1]).toContain("507");expect(test.lines[1]).toContain("abgelehnt");
 expect(test.log.total("busy")).toBe(1);expect(test.log.total("capacity")).toBe(1);
});

test("a flush says what the window still holds, and a failing report never reaches the request",()=>{
 const test=rig();
 test.log.record("capacity","a");test.advance(5_000);test.log.record("capacity","b");test.log.record("capacity","c");
 test.log.flush();
 expect(test.lines.length).toBe(2);expect(test.lines[1]).toContain("refused 2 write(s)");
 test.log.flush();expect(test.lines.length,"nothing pending, nothing said").toBe(2);
 const broken=createRemoteCacheRefusalLogV1({report:()=>{throw Error("closed");},intervalMilliseconds:1000});
 expect(()=>broken.record("busy")).not.toThrow();
});

test("a window names the machines that were refused most, at most three, in both languages, and starts anew with the next window",()=>{
 const test=rig();
 test.log.record("busy",undefined,"10.0.0.9");
 for(let index=0;index<4;index++)test.log.record("busy",undefined,"10.0.0.1");
 for(let index=0;index<2;index++)test.log.record("busy",undefined,"10.0.0.2");
 test.log.record("busy",undefined,"10.0.0.3");test.log.record("busy",undefined,"10.0.0.4");test.log.record("busy");
 test.advance(60_000);test.log.record("busy",undefined,"10.0.0.5");
 expect(test.lines.length).toBe(2);expect(test.lines[0]).toContain("10.0.0.9 x 1");
 expect(test.lines[1]).toContain("most from: 10.0.0.1 x 4, 10.0.0.2 x 2, 10.0.0.3 x 1)");
 expect(test.lines[1]).toContain("am meisten von: 10.0.0.1 x 4, 10.0.0.2 x 2, 10.0.0.3 x 1)");
 expect(test.lines[1]).not.toContain("10.0.0.4");
 test.advance(60_000);test.log.record("busy",undefined,"10.0.0.6");
 expect(test.lines[2]).toContain("10.0.0.6 x 1");expect(test.lines[2]).not.toContain("10.0.0.1");
});

test("a background refusal has its own kind and sentence",()=>{
 const test=rig();test.log.record("background");
 expect(test.lines[0]).toContain("background traffic");expect(test.lines[0]).toContain("Hintergrundverkehr");expect(test.log.total("background")).toBe(1);
});

test("every 503 is counted under what held it and said in both languages, so a flood of one machine is not read as a full server",()=>{
 const test=rig();
 for(const kind of ["busy","peer","bulk","queue","memory"] as const)test.log.record(kind);
 expect(test.lines.length).toBe(5);
 expect(test.lines.map(line=>line.includes(" / ")&&line.includes("503")&&line.includes("seit dem Start"))).toEqual([true,true,true,true,true]);
 expect(test.lines[1]).toContain("one machine");expect(test.lines[2]).toContain("upload");expect(test.lines[3]).toContain("queue");expect(test.lines[4]).toContain("memory budget");
 for(const kind of ["busy","peer","bulk","queue","memory"] as const)expect(test.log.total(kind)).toBe(1);
 test.advance(1_000);test.log.record("peer");test.log.flush();
 expect(test.log.total("peer")).toBe(2);
});
