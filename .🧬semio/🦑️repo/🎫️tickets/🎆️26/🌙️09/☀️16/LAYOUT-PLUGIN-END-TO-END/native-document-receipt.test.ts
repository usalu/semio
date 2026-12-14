import { expect, test } from "bun:test";
import presentedFixture from "./native-presented-surface.fixture.json";
import { blake3 } from "@noble/hashes/blake3.js";
import { nativeDocumentReceiptPortV1, nativeReceiptDigestV1 } from "./native-document-receipt.ts";
import { nativeDocumentReceiptObserverV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/🧾️receipt-observer/🟦️.ts";
import { runOwnedCommand } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts";
import { withSignedNativeLaunchesV1 } from "../../../../../../../🌎️hub/🧪️tests/🤝️two-client-document/🖼️layout-signed-original/🪪️native-author/🟦️.ts";
import { observeNativeRestartV1 } from "./native-window-continuation.ts";

const digest = (value:string) => nativeReceiptDigestV1("native-document/v1", value);
const line = (document:string, instance=7, generation=9, window="c") => `[TRACE] native-document-surface stage=guest-rendered instance=${instance} generation=${generation} document=${digest(document)} surface=${"b".repeat(64)} window=${window.repeat(64)}`;
const presentedLine = (document:string, instance=7, generation=9, window="c", frame="4") => `[TRACE] native-document-surface stage=presented instance=${instance} generation=${generation} frame=${frame} physical=macos:123 document=${digest(document)} surface=${"b".repeat(64)} window=${window.repeat(64)}`;
const request = {pid:101,stateScopeId:"held-state",spaceId:"space",documentId:"doc-a"};
const signal = new AbortController().signal;
const port = (live=()=>true) => nativeDocumentReceiptPortV1({...request,isLive:live,recheckState:async()=>{}});

test("receipt digest matches independent BLAKE3 with exact UTF-8 length framing",()=>{
    const domain=Buffer.from("native-document/v1"), value=Buffer.from("doc-ä"), a=Buffer.alloc(8), b=Buffer.alloc(8);
    a.writeBigUInt64LE(BigInt(domain.length)); b.writeBigUInt64LE(BigInt(value.length));
    expect(nativeReceiptDigestV1("native-document/v1","doc-ä")).toBe(Buffer.from(blake3(Buffer.concat([a,domain,b,value]))).toString("hex"));
});

test("document port rejects foreign child, scope, missing and ambiguous receipts",async()=>{
    const good=port(); good.accept(101,line("doc-a")); good.accept(101,line("doc-a"));
    expect(await good.verifyDocument(request,signal)).toBe(true);
    expect(await good.verifyDocument({...request,documentId:"other"},signal)).toBe(false);
    expect(await good.verifyDocument({...request,stateScopeId:"other"},signal)).toBe(false);
    const foreign=port(); foreign.accept(101,line("other")); expect(await foreign.verifyDocument(request,signal)).toBe(false);
    const child=port(); child.accept(102,line("doc-a")); expect(await child.verifyDocument(request,signal)).toBe(false);
    const ambiguous=port(); ambiguous.accept(101,line("doc-a")); ambiguous.accept(101,line("doc-a",7,10)); expect(await ambiguous.verifyDocument(request,signal)).toBe(false);
    const dead=port(()=>false); dead.accept(101,line("doc-a")); expect(await dead.verifyDocument(request,signal)).toBe(false);
});

test("owned child observer forwards its receipt lane only from its own stderr and PID",async()=>{
    let spawned=0; const received:Array<{pid:number;line:string}>=[];
    const observer=nativeDocumentReceiptObserverV1(pid=>{spawned=pid},(pid,value)=>received.push({pid,line:value}));
    const expected=line("doc-a"), shown=presentedLine("doc-a"), program=`process.stdout.write(${JSON.stringify(expected+"\n")});process.stderr.write(${JSON.stringify("secret unrelated\n"+expected+"\n"+shown+"\n")});`;
    await runOwnedCommand("node",["-e",program],process.cwd(),"receipt-child",5000,{stdout:"ignore",onSpawn:observer.onSpawn,onLine:observer.onLine});
    expect(spawned).toBeGreaterThan(1); expect(received).toEqual([{pid:spawned,line:expected},{pid:spawned,line:shown}]);
},10000);

test("signed launch retains each exact receipt until the held child window is observed",async()=>{
    let ordinal=0, finish:(()=>void)|undefined;
    const observed:number[]=[];
    await withSignedNativeLaunchesV1(async(onSpawn,onReceipt)=>{
        const pid=101+(ordinal++); onSpawn?.(pid); onReceipt?.(pid,line("doc-a")); onReceipt?.(pid,presentedLine("doc-a"));
        await new Promise<void>(resolve=>{finish=resolve});
    },async launch=>{
        const scope={...request,expectedEditWitness:"edit",control:{signal},recheckState:async()=>{},launch};
        const result=await observeNativeRestartV1(scope,{
            document:(pid,isLive)=>nativeDocumentReceiptPortV1({...request,pid,isLive,recheckState:scope.recheckState}),
            observe:async(_ordinal,pid)=>({version:1 as const,pid,stateScopeId:request.stateScopeId,spaceId:request.spaceId,documentId:request.documentId,windowId:"123",editWitness:"edit",screenshotSha256:"a".repeat(64),accessibilitySha256:"b".repeat(64)}),
            publish:async(stage,_ordinal,pid)=>{if(stage==="observed"){observed.push(pid);finish?.();}},
        }).finally(()=>finish?.());
        expect(result.map(item=>item.pid)).toEqual([101,102]);
    });
    expect(observed).toEqual([101,102]);
});

test("presented receipt is a distinct exact-child phase and rejects foreign identity",async()=>{
    const presented=(document:string,window="c",frame="4")=>`[TRACE] native-document-surface stage=presented instance=7 generation=9 frame=${frame} physical=macos:123 document=${digest(document)} surface=${"b".repeat(64)} window=${window.repeat(64)}`;
    const good=port();good.accept(101,line("doc-a"));expect(await good.verifyPresented({...request,windowId:"123"},signal)).toBe(false);good.accept(101,presented("doc-a"));expect(await good.verifyPresented({...request,windowId:"123"},signal)).toBe(true);
    const foreign=port();foreign.accept(101,line("doc-a"));foreign.accept(101,presented("other"));expect(await foreign.verifyPresented({...request,windowId:"123"},signal)).toBe(false);
    const wrongWindow=port();wrongWindow.accept(101,line("doc-a"));wrongWindow.accept(101,presented("doc-a","d"));expect(await wrongWindow.verifyPresented({...request,windowId:"123"},signal)).toBe(false);
    const bad=port();bad.accept(101,line("doc-a"));bad.accept(101,presented("doc-a","c","04"));expect(await bad.verifyPresented({...request,windowId:"123"},signal)).toBe(false);
});

test("stable presented frames remain bounded past 1024 and identity conflicts refuse",async()=>{
    for(const row of presentedFixture.streams){
        const stable=port();stable.accept(101,line("doc-a"));
        for(let i=1;i<=row.frames;i++){stable.accept(101,line("doc-a"));stable.accept(101,presentedLine("doc-a",7,9,"c",String(i)));}
        stable.accept(101,presentedLine("doc-a",7,9,"c",String(row.frames)));
        if(row.conflict)stable.accept(101,presentedLine("doc-a",7,9,"d",String(row.frames+1)));
        expect(await stable.verifyPresented({...request,windowId:"123"},signal),row.name).toBe(row.accepted);
    }
    const foreign=port();foreign.accept(101,line("doc-a"));foreign.accept(101,presentedLine("doc-a"));foreign.accept(101,presentedLine("other",7,9,"c","5"));
    expect(await foreign.verifyPresented({...request,windowId:"123"},signal)).toBe(false);
    const stale=port();stale.accept(101,line("doc-a"));stale.accept(101,presentedLine("doc-a",7,9,"c","6"));stale.accept(101,presentedLine("doc-a",7,9,"c","5"));
    expect(await stale.verifyPresented({...request,windowId:"123"},signal)).toBe(false);
});

test("malformed Native receipt from the original child is not silently discarded",async()=>{
    const receipt=port(), observer=nativeDocumentReceiptObserverV1(undefined,(pid,value)=>receipt.accept(pid,value));
    observer.onSpawn(101);observer.onLine(line("doc-a"),"stderr");observer.onLine(presentedLine("doc-a"),"stderr");
    expect(await receipt.verifyPresented({...request,windowId:"123"},signal)).toBe(true);
    observer.onLine("[TRACE] native-document-surface stage=presented frame=broken","stderr");
    expect(await receipt.verifyPresented({...request,windowId:"123"},signal)).toBe(false);
});

test("presented physical window must match the captured OS window",async()=>{
 const actual=port();actual.accept(101,line("doc-a"));actual.accept(101,presentedLine("doc-a"));
 expect(await actual.verifyPresented({...request,windowId:"123"},signal)).toBe(true);
 expect(await actual.verifyPresented({...request,windowId:"124"},signal)).toBe(false);
 const invalid=port();invalid.accept(101,line("doc-a"));invalid.accept(101,presentedLine("doc-a").replace("macos:123","macos:0"));
 expect(await invalid.verifyPresented({...request,windowId:"123"},signal)).toBe(false);
 const overflow=port();overflow.accept(101,line("doc-a"));overflow.accept(101,presentedLine("doc-a").replace("macos:123","macos:4294967296"));expect(await overflow.verifyPresented({...request,windowId:"4294967296"},signal)).toBe(false);
 const changed=port();changed.accept(101,line("doc-a"));changed.accept(101,presentedLine("doc-a"));changed.accept(101,presentedLine("doc-a").replace("macos:123","macos:124"));expect(await changed.verifyPresented({...request,windowId:"123"},signal)).toBe(false);
});

test("presented window handoff waits for both matching receipts and cancels",async()=>{
 const actual=port(), controller=new AbortController();let resolved=false;
 const waiting=actual.waitPresented(request,controller.signal).then(value=>{resolved=true;return value});
 actual.accept(101,presentedLine("doc-a"));await Promise.resolve();expect(resolved).toBe(false);
 actual.accept(101,line("doc-a"));expect(await waiting).toBe("123");
 const pending=port(), cancelled=new AbortController(), result=pending.waitPresented(request,cancelled.signal);
 cancelled.abort();await expect(result).rejects.toThrow();
 const foreign=port();foreign.accept(102,line("doc-a"));await expect(foreign.waitPresented(request,signal)).rejects.toThrow();
 const mismatched=port();mismatched.accept(101,line("doc-a"));mismatched.accept(101,presentedLine("doc-a",7,9,"d"));await expect(mismatched.waitPresented(request,signal)).rejects.toThrow();
});

test("restart publishes the exact presented window before external observation",async()=>{
 let round=0,finish:(()=>void)|undefined;const published:Array<[number,number,string]>=[];
 const scope={...request,expectedEditWitness:"edit",control:{signal},recheckState:async()=>{},launch:async(onSpawn:(pid:number)=>void,onReceipt?:(pid:number,line:string)=>void)=>{const pid=101+round++;onSpawn(pid);onReceipt?.(pid,line("doc-a"));onReceipt?.(pid,presentedLine("doc-a"));await new Promise<void>(resolve=>{finish=resolve});}};
 const result=await observeNativeRestartV1(scope,{document:(pid,isLive)=>nativeDocumentReceiptPortV1({...request,pid,isLive,recheckState:scope.recheckState}),publish:async(stage)=>{if(stage==="observed")finish?.()},publishPresented:async(ordinal,pid,windowId)=>{published.push([ordinal,pid,windowId])},observe:async(ordinal,pid)=>{expect(published[ordinal-1]).toEqual([ordinal,pid,"123"]);return {version:1 as const,pid,stateScopeId:request.stateScopeId,spaceId:request.spaceId,documentId:request.documentId,windowId:"123",editWitness:"edit",screenshotSha256:"a".repeat(64),accessibilitySha256:"b".repeat(64)}}}).finally(()=>finish?.());
 expect(result).toHaveLength(2);expect(published).toEqual([[1,101,"123"],[2,102,"123"]]);
});
