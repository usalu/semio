/** 🐘️ Contract: known giant owners are dispatched ahead up to the giant limit at once, independent of the width of the regular look-ahead, and they neither fill nor wait for the regular width.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {createDiscoveryAheadV1} from "../../🟦️.ts";
const setup=(width:number)=>{
 const started:string[]=[],open=new Map<string,()=>void>();let live=0,peak=0;
 const ahead=createDiscoveryAheadV1<string,string>({key:request=>request,width:()=>width,start:request=>{started.push(request);live++;peak=Math.max(peak,live);return new Promise<string>(resolve=>{open.set(request,()=>{live--;resolve(request);});});}});
 return {ahead,started,open,peak:()=>peak};
};
const giant=(request:string)=>request.startsWith("g");
test("giants start together up to the giant limit and not beyond",()=>{
 const {ahead,started}=setup(2);
 expect(ahead.aheadHeavy(["a","g1","b","g2","g3","g4"],giant,3)).toBe(3);
 expect(started).toEqual(["g1","g2","g3"]);expect(ahead.heavyRunning).toBe(3);
});
test("giants do not use the regular width and the regular width does not wait for giants",()=>{
 const {ahead,started}=setup(2);
 ahead.aheadHeavy(["g1","g2"],giant,2);
 expect(ahead.ahead(["a","b","c"])).toBe(2);
 expect(started).toEqual(["g1","g2","a","b"]);
});
test("a finished giant frees its slot for the next giant and a taken giant is not started twice",async()=>{
 const {ahead,started,open}=setup(1);
 ahead.aheadHeavy(["g1","g2"],giant,1);
 expect(started).toEqual(["g1"]);
 open.get("g1")!();await Promise.resolve();await Promise.resolve();
 expect(ahead.aheadHeavy(["g1","g2"],giant,1)).toBe(1);
 expect(started).toEqual(["g1","g2"]);
 const taken=ahead.take("g2");open.get("g2")!();expect(await taken).toBe("g2");expect(started).toEqual(["g1","g2"]);
});
