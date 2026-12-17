import {plugin} from "bun";
import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
import {readFile} from "node:fs/promises";
import {resolve,dirname} from "node:path";
const target=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts");
let source=await readFile(target,"utf8");assert.equal(new Bun.CryptoHasher("sha256").update(source).digest("hex"),"8f158125a05c7894fe4a7f4145f4ba9a06131774521bd6565a9d8cc8c4f3a907");
const anchor='    } catch (actionError) {\n      if (actionError instanceof SemioFaultError && actionError.fault.code === STALE_FAULT_CODE && attempt < STALE_RETRY_LIMIT) continue;';
assert.equal(source.split(anchor).length,2);
const insert=`    } catch (actionError) {
      const guestRefusal = guestRefusalFaultV1(browserActorMatchedRejectionReasonV1(actionError));
      if (guestRefusal !== null) {
        if (propagateFailure) throw actionError;
        const notice = settledFaultNoticeV1(guestRefusal, targetSession.app, uiTerminologyRef.current);
        if (inputOriginNotifiesV1(inputOrigin)) core.showTransientNotice(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
        return refuse("dispatch-failed", faultRefusalDetailV1(notice.code, guestRefusal.message), true);
      }
      if (actionError instanceof SemioFaultError && actionError.fault.code === STALE_FAULT_CODE && attempt < STALE_RETRY_LIMIT) continue;`;
const requests=resolve("🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📮️requests/🟦️.ts");
const barrel=resolve("🧰️framework/📦️packages/🟦️typescript/🌐️browser-bundle/🎯️action-handoff/📮️requests/🟦️.ts");
let barrelSource=await readFile(barrel,"utf8");assert.equal(new Bun.CryptoHasher("sha256").update(barrelSource).digest("hex"),"ee75719d6ee8981eef491101c6455339e47f580573a0256763073e7d4e77743d");
let mailboxSource=await readFile(requests,"utf8");assert.equal(new Bun.CryptoHasher("sha256").update(mailboxSource).digest("hex"),"97c8ef63f913ad3a9652dbbaf771890b385693cbf73cb8cae7f183b39387d773");
if(process.argv.includes("--candidate")){source=source.replace(anchor,insert).replace('import { browserActorActionRefusalReasonV1 }','import { browserActorActionRefusalReasonV1, browserActorMatchedRejectionReasonV1 }');barrelSource=barrelSource.replace("BrowserActorActionMailboxV1, browserActorActionRefusalReasonV1", "BrowserActorActionMailboxV1, browserActorActionRefusalReasonV1, browserActorMatchedRejectionReasonV1");mailboxSource=mailboxSource.replace('/** 🪪️ A bounded FIFO','class BrowserActorRejectedActionErrorV1 extends Error {}\nexport function browserActorMatchedRejectionReasonV1(error: unknown): string | undefined { return error instanceof BrowserActorRejectedActionErrorV1 ? error.message : undefined; }\n\n/** 🪪️ A bounded FIFO').replace('current.reject(new Error(result.reason))','current.reject(new BrowserActorRejectedActionErrorV1(result.reason))');}
await plugin({name:"signed-guest-refusal",setup(b){b.onLoad({filter:/program-dispatch\/🟦️[.]ts$/},async a=>({contents:source,loader:"ts",resolveDir:dirname(a.path)}));b.onLoad({filter:/📮️requests\/🟦️[.]ts$/},async a=>a.path===requests?({contents:mailboxSource,loader:"ts",resolveDir:dirname(a.path)}):a.path===barrel?({contents:barrelSource,loader:"ts",resolveDir:dirname(a.path)}):undefined);}});
const {syncShellLabelLocale}=await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🏷️labels/🟦️.tsx"));syncShellLabelLocale("en");
const {dispatchDirectBrowserActorAction}=await import(target);
const {BrowserActorActionMailboxV1}=await import(resolve("🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📮️requests/🟦️.ts"));
const base=await Bun.file(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧪️tests/🧫️fixtures/🔣️.json")).json();
const fixture=await Bun.file(new URL("./signed-guest-refusal.fixture.json",import.meta.url)).json();
const {kind,payload,actionSequence,...owner}=base.request;
const db=new Database(":memory:");const oracle=db.query("select case when ? like 'action-guest-refused:%' then 'dispatch-failed' when ? like '%queue full%' then 'queue-full' else 'dispatch-failed' end as reason");
assert.equal((oracle.get(fixture.guestReason,fixture.guestReason) as any).reason,"dispatch-failed");assert.equal((oracle.get(fixture.transportReason,fixture.transportReason) as any).reason,"queue-full");db.close();
async function exercise(reason:string,origin="gesture",propagate=false,forged=false){let sent:any;const notices:string[]=[];const mailbox=new BrowserActorActionMailboxV1((request:any)=>{sent=request});
 const action=dispatchDirectBrowserActorAction({dispatchDirectBrowserActorCommand:async()=>{if(forged)throw new Error(reason);const promise=mailbox.dispatchCommand(owner,base.actionInvocation,base.commandViewState);assert(sent);const result={...base.rejected,scope:sent.scope,verifiedSurfaceId:sent.verifiedSurfaceId,appChannelVersion:sent.appChannelVersion,activationGeneration:sent.activationGeneration,instanceId:sent.instanceId,surfaceRevision:sent.surfaceRevision,actionSequence:sent.actionSequence,reason};assert.equal(mailbox.settle({...result,activationGeneration:"42"}),false,"foreign owner must not settle");assert.equal(mailbox.settle(result),true);return promise},uiTerminologyRef:{current:"native"},directBrowserActor:{},targetSession:{pluginId:"x",instanceId:1,app:{id:"editor",windowKinds:[],faultNotices:[{code:"sample.frame.invalid",label:{native:{en:"Frame invalid",de:"Rahmen ungültig"},reuse:{en:"Frame invalid",de:"Rahmen ungültig"}}}]},viewState:{}},dispatchViewState:{},action:{controllerId:"c",action:"paintStroke",commandAddress:base.actionInvocation.address},dispatchExtraInstances:[],dispatchWindowId:undefined,inputSeq:1,inputOrigin:origin,applied:()=>({kind:"applied"}),refuse:(reason:string,detail:string)=>({kind:"refused",reason,detail}),refusalReasonForError:(error:Error)=>({reason:/queue full/.test(error.message)?"queue-full":"dispatch-failed",detail:error.message}),core:{showTransientNotice(text:string){notices.push(text)}},propagateFailure:propagate} as never);
 const outcome=await action;mailbox.close("done");return {outcome,notices}}
const guest=await exercise(fixture.guestReason);assert.deepEqual(guest.outcome,{kind:"refused",reason:"dispatch-failed",detail:fixture.guestDetail});assert.equal(guest.notices.length,0);
const user=await exercise(fixture.guestReason,"user");assert.equal(user.notices.length,1);
await assert.rejects(()=>exercise(fixture.guestReason,"gesture",true),/action-guest-refused/);
const forged=await exercise(fixture.guestReason,"gesture",false,true);assert.equal(forged.outcome.reason,"queue-full","unmatched Error cannot assert a guest fault");
const transport=await exercise(fixture.transportReason);assert.equal(transport.outcome.reason,"queue-full");
console.log("real mailbox rejection keeps guest fault classification and exact owner");
