import assert from "node:assert/strict";
import {createTwoFilesPatch} from "diff";

const framework="🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/",worker="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/",schema="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json",barrel="🧰️framework/📦️packages/🟦️typescript/🌐️browser-bundle/🎯️action-handoff/🟦️.ts";
const files=new Map([[framework+"📤️publication/🟦️.ts","2b5cd228ae80f66385b004a814448d99421de819b630abe11030a40d6bf2018c"],[framework+"🟦️.ts","6a3b1108468a75a4f7a1ad1d8b7162001f191b4e4f39bd21a1a589e00d1997dd"],[framework+"📮️requests/🟦️.ts","ba15edf777d8e210c3e702a7262a90866251fe386de88d7142c24bf4af744a34"],[worker+"🧷️actor-reservation/📤️turn-effects/🟦️.ts","c38bc5fcb2940180f4fdca42a30bf4376645542c7f9df7977adbb65985e3e327"],[worker+"🧷️actor-reservation/🎯️action-dispatch/🟦️.ts","caa28d06cb8875b2df27400bbf916e18f363e9319ae36d10dab2026687e714ed"],[worker+"🧩️actor-wire-helpers/🟦️.ts","49a29fde495f89f09512869f6480cd954bd23c1a344f2a3721626e182c9be04d"],[schema,"92ec83a2bcd5d6ded972a92116d6d9ef0fbb6828e7b9b5b1af83461b39108eb5"],[barrel,"64e1d3e5db4eaa8dc7e271ebcee43f80a39a66e71b84c798cdb930cb21b88ce7"]]);
const shell="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/";
files.set(shell+"🟦️.ts","83eb1ba374cbb78d2bd293666be46620aec6fc076c6c3ba463f5d54629871b40");
files.set(shell+"🚀️program-dispatch/🟦️.ts","849bbca8a5bd73f1242ace7f8a0d61c6669bdc4ac5ddff74d3cf48a9b10dd53c");
const sha=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex"),once=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"anchor drift: "+a);return s.replace(a,b);};
export async function build(){
 const original=new Map<string,string>(),candidate=new Map<string,string>();for(const [path,digest] of files){const s=await Bun.file(path).text();assert.equal(sha(s),digest,"source drift: "+path);original.set(path,s);candidate.set(path,s);}
 const edit=(path:string,a:string,b:string)=>candidate.set(path,once(candidate.get(path)!,a,b));
 const common=framework+"🟦️.ts",pub=framework+"📤️publication/🟦️.ts",mail=framework+"📮️requests/🟦️.ts",helper=worker+"🧩️actor-wire-helpers/🟦️.ts",effects=worker+"🧷️actor-reservation/📤️turn-effects/🟦️.ts",dispatch=worker+"🧷️actor-reservation/🎯️action-dispatch/🟦️.ts";
 edit(common,'  readonly downloadChunk?: { readonly operationId: string; readonly bytes: readonly number[] | null };','  readonly cancellationDisposition?: "publication-won";\n  readonly downloadChunk?: { readonly operationId: string; readonly bytes: readonly number[] | null };');
 edit(common,'["reason", "downloadChunk"]','["reason", "downloadChunk", "cancellationDisposition"]');
 edit(common,'  let downloadChunk: BrowserActorActionResultV1["downloadChunk"];',`  const cancellationDisposition = source.cancellationDisposition;
  if (cancellationDisposition !== undefined && (cancellationDisposition !== "publication-won" || source.outcome !== "guest-applied" || source.downloadChunk !== undefined)) throw new Error("browserActorActionResult.cancellationDisposition: invalid");
  let downloadChunk: BrowserActorActionResultV1["downloadChunk"];`);
 edit(common,'    ...(downloadChunk === undefined ? {} : { downloadChunk }),','    ...(downloadChunk === undefined ? {} : { downloadChunk }),\n    ...(cancellationDisposition === undefined ? {} : { cancellationDisposition }),');
 const checker=`/** 🛂️ Only an exact typed cancellation invocation may receive its bounded disposition. */
export function browserActorCancellationInvocationV1(value:unknown):boolean {
  if (!value || typeof value!=="object" || Array.isArray(value)) return false;
  const {address,arguments:args}=value as {address?:unknown;arguments?:unknown};
  if (!address || typeof address!=="object" || Array.isArray(address) || (address as Record<string,unknown>).actionId!=="cancelTypedOperation") return false;
  if (!args || typeof args!=="object" || Array.isArray(args)) return false;
  const record=args as Record<string,unknown>,keys=Object.keys(record);
  return keys.every(key=>key==="operationId"||key==="generation"||key==="windowId") && typeof record.operationId==="string" && /^[0-9a-f]{16}$/u.test(record.operationId) && typeof record.generation==="string" && /^[0-9a-f]{16}$/u.test(record.generation) && (record.windowId===undefined || (typeof record.windowId==="string" && record.windowId===(address as Record<string,unknown>).windowInstanceId));
}

`;
 edit(common,'/** 🧺️ `prefix`, then `detail`',checker+'/** 🧺️ `prefix`, then `detail`');
 edit(barrel,'browserActorActionOwnerMatchesV1,','browserActorActionOwnerMatchesV1, browserActorCancellationInvocationV1,');
 edit(pub,'readonly historyPatch: BrowserActorHistoryPatchBytesV1 } | { readonly kind: "error"','readonly historyPatch: BrowserActorHistoryPatchBytesV1; readonly cancellationDisposition?: "publication-won" } | { readonly kind: "error"');
 edit(pub,'bytes: Uint8Array, actionSequence: number): BrowserActorCommandPublicationV1 {','bytes: Uint8Array, actionSequence: number, cancellationExpected = false): BrowserActorCommandPublicationV1 {');
 edit(pub,'  return { kind: "invocation", projection: decodeInvocationResultPacks(frame.Invocation), historyPatch: historyPatchBytes(frame.Invocation.history_patch) };',`  let cancellationDisposition: "publication-won" | undefined;
  if (cancellationExpected) {
    if (!frame.Invocation.output.length) throw new Error("browser-actor-publication: missing cancellation output");
    const output=decodePackValue(new Uint8Array(frame.Invocation.output));
    if (output === false) cancellationDisposition="publication-won";
    else if (output !== null) throw new Error("browser-actor-publication: invalid cancellation output");
  }
  return { kind: "invocation", projection: decodeInvocationResultPacks(frame.Invocation), historyPatch: historyPatchBytes(frame.Invocation.history_patch), ...(cancellationDisposition === undefined ? {} : {cancellationDisposition}) };`);
 edit(mail,'browserActorActionOwnerMatchesV1, parseBrowserActorActionRequestV1','browserActorActionOwnerMatchesV1, browserActorCancellationInvocationV1, parseBrowserActorActionRequestV1');
 edit(mail,'import type { ActionInvocation, CommandInvocation, UiIntent, PluginViewState } from "@semio-tech/framework";','import type { ActionInvocation, CommandInvocation, UiIntent, PluginViewState } from "@semio-tech/framework";\nimport { decodeAppCommand } from "../../../🧾️app-channel/🎛️command-codec/🟦️.ts";\nimport { decodePackValue } from "../../../🎁️packs/🟦️.ts";');
 edit(mail,'  readonly request: BrowserActorActionRequestV1;','  readonly request: BrowserActorActionRequestV1;\n  readonly cancellationExpected: boolean;');
 edit(mail,'createBrowserActorAppCommandRequestV1({ ...owner, actionSequence }, invocation, viewState));','createBrowserActorAppCommandRequestV1({ ...owner, actionSequence }, invocation, viewState), browserActorCancellationInvocationV1(invocation));');
 edit(mail,'private dispatchRequest(create: (actionSequence: number) => BrowserActorActionRequestV1):','private dispatchRequest(create: (actionSequence: number) => BrowserActorActionRequestV1, candidateCancellation = false):');
 edit(mail,'this.queue.push({ request, resolve, reject, timer: null });',`let cancellationExpected=false;
      if (candidateCancellation && request.payload.kind === "app-command") {
        const command=decodeAppCommand(Uint8Array.from(request.payload.bytes));
        if ("Command" in command) cancellationExpected=browserActorCancellationInvocationV1(decodePackValue(Uint8Array.from(command.Command.command)));
      }
      this.queue.push({ request, cancellationExpected, resolve, reject, timer: null });`);
 edit(mail,'    if (!browserActorActionOwnerMatchesV1(current.request, result)) return false;','    if (!browserActorActionOwnerMatchesV1(current.request, result)) return false;\n    if (result.cancellationDisposition !== undefined && !current.cancellationExpected) return false;');
 edit(helper,'import type { BrowserActorActionRequestV1,','import { browserActorCancellationInvocationV1 } from "@semio-tech/framework/browser-bundle/action-handoff";\nimport type { BrowserActorActionRequestV1,');
 edit(helper,'Readonly<{ bytes: Uint8Array; surfaceKey: string; actionId: string | undefined }>','Readonly<{ bytes: Uint8Array; surfaceKey: string; actionId: string | undefined; cancellationExpected: boolean }>');
 edit(helper,'  return { bytes, surfaceKey: windowKindId, actionId };','  return { bytes, surfaceKey: windowKindId, actionId, cancellationExpected: browserActorCancellationInvocationV1(invocation) };');
 edit(helper,'readonly sequence: number; frames: number; commit:','readonly sequence: number; readonly cancellationExpected?: boolean; cancellationDisposition?: "publication-won"; frames: number; commit:');
 edit(effects,'decodeBrowserActorCommandPublicationV1(payload, mode.sequence)','decodeBrowserActorCommandPublicationV1(payload, mode.sequence, mode.cancellationExpected)');
 edit(effects,'          if (mode.kind === "app-command") commandPublication = publication as Extract<BrowserActorCommandPublicationV1, { readonly kind: "invocation" }>;','          if (mode.kind === "app-command") {\n            commandPublication = publication as Extract<BrowserActorCommandPublicationV1, { readonly kind: "invocation" }>;\n            if (commandPublication.cancellationDisposition !== undefined) mode.cancellationDisposition = commandPublication.cancellationDisposition;\n          }');
 edit(dispatch,'kind: payload.kind, sequence: request.actionSequence, frames: 0','kind: payload.kind, sequence: request.actionSequence, cancellationExpected: command?.cancellationExpected ?? false, frames: 0');
 edit(dispatch,'        return browserActorActionDisposition(request, "guest-applied", mutationCount, publication.commit, parseBrowserActorHostEffectBytesV1(publication.hostEffects), undefined, parseBrowserActorHistoryPatchBytesV1(publication.historyPatches));',`        const result=browserActorActionDisposition(request, "guest-applied", mutationCount, publication.commit, parseBrowserActorHostEffectBytesV1(publication.hostEffects), undefined, parseBrowserActorHistoryPatchBytesV1(publication.historyPatches));
        if (publication.cancellationDisposition === undefined) return result;
        if (!publication.cancellationExpected) throw new Error("action-publication-mismatch");
        return {...result,cancellationDisposition:publication.cancellationDisposition};`);
 const program=shell+"🚀️program-dispatch/🟦️.ts";
 edit(program,'{ dispatchDirectBrowserActorCommand, uiTerminologyRef, directBrowserActor,','{ dispatchDirectBrowserActorCommand, uiTerminologyRef, currentOwner, directBrowserActor,');
 edit(program,'  readonly directBrowserActor: ReturnType<ShellCoreAfterShellUriAndDocuments["directBrowserActorForSession"]>;','  readonly currentOwner: () => boolean;\n  readonly directBrowserActor: ReturnType<ShellCoreAfterShellUriAndDocuments["directBrowserActorForSession"]>;');
 edit(program,'      return applied(result.commit ?? undefined);',`      if (result.cancellationDisposition === "publication-won") {
        if (!currentOwner() || operationDocumentCancellationTargetV1(action,targetSession.instanceId) === undefined) return refuse("owner-mismatch", "typed operation owner is no longer current");
        const code=OPERATION_ALREADY_FINISHED_CODE_V1;
        const notice=appFaultNoticeV1({code,severity:"info"},targetSession.app,uiTerminologyRef.current);
        if (notice !== null) core.showTransientNotice(notice.text,notice.kind,notice.code);
        return refuse("not-applied",code,notice !== null);
      }
      return applied(result.commit ?? undefined);`);
 edit(shell+"🟦️.ts",'dispatchDirectBrowserActorAction({ dispatchDirectBrowserActorCommand, uiTerminologyRef, directBrowserActor: actor,','dispatchDirectBrowserActorAction({ dispatchDirectBrowserActorCommand, uiTerminologyRef, currentOwner:()=>isCurrentEffectOwner(actionOwner), directBrowserActor: actor,');
 const parsed=JSON.parse(candidate.get(schema)!);const result=parsed.definitions.result.allOf[1];result.properties.cancellationDisposition={const:"publication-won"};result.allOf.push({if:{required:["cancellationDisposition"]},then:{properties:{outcome:{const:"guest-applied"}},not:{required:["downloadChunk"]}}});candidate.set(schema,JSON.stringify(parsed,null,2)+"\n");
 return {original,candidate};
}
if(import.meta.main){const {original,candidate}=await build();let patch="";for(const [path,value] of candidate){assert.notEqual(value,original.get(path),"unchanged "+path);patch+=createTwoFilesPatch(path,path,original.get(path)!,value,"baseline","candidate");console.log(JSON.stringify({path,base:sha(original.get(path)!),candidate:sha(value)}));}await Bun.write(new URL("./🗑️generated/signed-cancel-carrier.patch",import.meta.url),patch);}
