import {expect,test} from "bun:test";
import {admissionWaitedMillisecondsV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {admitNativeLeaseV1,nativeLeaseRefusalV1,type NativeLeaseProcessV1,type NativeLeaseStartV1} from "../🟦️.ts";

type Fake=Readonly<{sent:string[];start:NativeLeaseStartV1;emit(line:string):void;report(line:string):void;close(code:number):void;killed():boolean}>;
function fake():Fake{
 const sent:string[]=[];let line:(value:string)=>void=()=>{},report:(value:string)=>void=()=>{},close:(code:number)=>void=()=>{},killed=false;
 const process:NativeLeaseProcessV1={send:text=>{sent.push(text);},onLine:handler=>{line=handler;},onReport:handler=>{report=handler;},onClose:handler=>{close=handler;},kill:()=>{killed=true;}};
 return{sent,start:()=>process,emit:value=>line(value),report:value=>report(value),close:code=>close(code),killed:()=>killed};
}
const base={root:"/r/u",capacityBytes:96*1024**3,classes:["cargo/check"],temperature:"cold" as const,label:"x",language:"en" as const};

test("the lease client selects the disjoint native operation",async()=>{
 const child=fake();let args:readonly string[]=[];
 const pending=admitNativeLeaseV1({...base,report:()=>{},start:request=>{args=request.args;return child.start(request);}});
 expect(args).toEqual(["cache","cargo-unit-hashes-lease","--store=/r/u","--language=en"]);
 child.close(1);await expect(pending).rejects.toThrow();
});

test("the lease client sends one admit line, forwards progress, counts the whole wait as an admission wait and answers uncontended and release over the protocol",async()=>{
 const child=fake(),lines:string[]=[],before=admissionWaitedMillisecondsV1();
 const pending=admitNativeLeaseV1({...base,report:text=>{lines.push(text);},start:child.start});
 child.emit(JSON.stringify({type:"report",line:"waiting"}));
 await Bun.sleep(30);
 child.emit(JSON.stringify({type:"admitted",id:"abc",reservedBytes:7,waitedMs:30}));
 const lease=await pending;
 expect(JSON.parse(child.sent[0]!)).toMatchObject({type:"admit",classes:["cargo/check"],temperature:"cold",capacityBytes:96*1024**3,minimumBytes:null});
 expect(lines).toEqual(["waiting"]);expect(admissionWaitedMillisecondsV1()-before).toBeGreaterThanOrEqual(25);
 expect([lease.id,lease.reservedBytes,lease.waitedMs]).toEqual(["abc",7,30]);
 const uncontended=lease.imageWriteUncontended();child.emit(JSON.stringify({type:"uncontended",value:true}));expect(await uncontended).toBe(true);
 const released=lease.release(async()=>123.9,"warm");await Bun.sleep(5);child.emit(JSON.stringify({type:"released"}));await released;
 expect(JSON.parse(child.sent.at(-1)!)).toEqual({type:"release",grownBytes:123,temperature:"warm"});expect(child.killed()).toBe(true);
});

test("a refusal throws, a child that ends before admission throws and an aborted signal ends the child",async()=>{
 const refusing=fake(),first=admitNativeLeaseV1({...base,report:()=>{},start:refusing.start});
 refusing.emit(JSON.stringify({type:"refused",reason:"invalid-request"}));await expect(first).rejects.toThrow();
 const dying=fake(),second=admitNativeLeaseV1({...base,report:()=>{},start:dying.start});dying.close(1);await expect(second).rejects.toThrow();
 const control=new AbortController(),waiting=fake(),third=admitNativeLeaseV1({...base,report:()=>{},signal:control.signal,start:waiting.start});
 control.abort();await expect(third).rejects.toThrow();expect(waiting.killed()).toBe(true);
});

test("a child that exits cleanly without an admitted or refused line is an explicit refusal in both languages, a refusal key of the native side is its catalog text and an unknown reason is named",async()=>{
 const silent=fake(),pending=admitNativeLeaseV1({...base,report:()=>{},start:silent.start});
 silent.emit("not json: a command that does not speak the lease protocol");silent.close(0);
 const error=await pending.then(()=>undefined,failure=>failure as Error&{key?:string});
 expect(error).toBeDefined();
 const keyed=nativeLeaseRefusalV1("cargo.native-lease-unavailable"),named=nativeLeaseRefusalV1("something-new");
 for(const refusal of [keyed,named,error!])expect(JSON.stringify(refusal)+refusal.message).toMatch(/lease/iu);
 expect(JSON.stringify(error)).toContain("cargo.native-lease-ended-before-admission");
 expect(JSON.stringify(named)).toContain("something-new");
 const cancelled=fake(),third=admitNativeLeaseV1({...base,report:()=>{},start:cancelled.start});
 cancelled.emit(JSON.stringify({type:"refused",reason:"cargo.native-lease-cancelled"}));cancelled.close(130);
 await expect(third).rejects.toThrow();
});
