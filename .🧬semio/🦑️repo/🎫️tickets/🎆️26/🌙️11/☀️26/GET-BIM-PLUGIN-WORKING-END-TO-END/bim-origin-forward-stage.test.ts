import { expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { MountReceiver } from "./bim-mount-receiver";
import Ajv from 'ajv';

const source = (dir: string, part: string) => {
  const base = new URL('./🗑️generated/' + dir + '/', import.meta.url);
  const review = JSON.parse(readFileSync(new URL('review.json', base), 'utf8'));
  const row = review.changes.find((item: {path:string}) => item.path.includes(part));
  return readFileSync(new URL(row.after, base), 'utf8');
};
const compile = async (text: string) => import('data:text/javascript;base64,' + Buffer.from(new Bun.Transpiler({loader:'ts',target:'bun'}).transformSync(text)).toString('base64'));
const origin = source('bim-outline-origin-stage', 'input-ledger');
const capture = await compile(origin.slice(origin.indexOf('export function inputActionWithWindowV1'), origin.indexOf('\n}', origin.indexOf('export function capturePaintedWindowDispatchV1')) + 2));
let parser = source('bim-action-paint-stage', 'action-handoff');
parser = 'const SEGMENTED_DOWNLOAD_CONTRACT = {chunkBytes: 4096};\n' + parser.split('\n').filter(line => !line.startsWith('import ') && !line.startsWith('export {') && !line.startsWith('export type {')).join('\n');
(globalThis as any).__paintParser = (await compile(parser)).parseBrowserActorActionRequestV1;
const dispatch = source('bim-origin-forward-stage', 'program-dispatch');
const direct = await compile('const undeclaredInteractionFaultV1=()=>null; const startedTypedOperationV1=()=>undefined;\n' + dispatch.slice(dispatch.indexOf('export async function dispatchDirectBrowserActorAction'), dispatch.indexOf('\n/** 🔁️')).replace('} catch (actionError) {', '} catch (actionError) { throw actionError;'));
const command = source('bim-origin-forward-stage', 'request-service-operation');
const start = command.indexOf('  const dispatchDirectBrowserActorCommand = useCallback(async (');
const end = command.indexOf('\n  return { requestServiceOperation', start);
const routed = await compile('const useCallback=(f)=>f; const commandHostIngressAvailableV1=()=>true; const browserInvocationDefinitionV1=()=>({}); const browserCommandHostIngressV1=()=>({}); const BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION=29; const browserMediaInvocationV1=(x)=>x; const captureBrowserActorEffectOwner=()=>({browserActor:{}}); const publishBrowserActorResult=()=>{}; const publishAcknowledgedInputV1=async()=>{}; const core={sealedInstancesRef:{current:{sealed:()=>false}},sessionWorkRef:{current:{begin:()=>()=>{}}}};\n' + command.slice(start,end) + '\nexport {dispatchDirectBrowserActorCommand};');
const mailbox = source('bim-origin-forward-stage', 'action-handoff/📮️requests');
const method = mailbox.slice(mailbox.indexOf('  async dispatchCommand('), mailbox.indexOf('\n  /** 💾️'));
const boxApi = await compile("const createBrowserActorAppCommandRequestV1=(owner)=>({...owner,kind:'browser-actor-action',payload:{kind:'ui-intent',bytes:[1]}}); const parseBrowserActorActionRequestV1=globalThis.__paintParser; export class Mailbox { sendPublication=true; request; dispatchRequest(f){this.request=f(1);return Promise.resolve({outcome:'applied'});}\n" + method + '\n}');
const first = {mount:{session:'s',sequence:1,type:'mount',windowId:'plan',kind:'plan',incarnation:'first'},revision:7};

async function route(withPaint: boolean) {
  const box = new boxApi.Mailbox();
  const actor = {current:()=>true,entry:{plugin:{},session:{pluginId:'p',instanceId:1}},identity:{instanceId:1,windowKindId:'plan'},retained:{scope:{spaceId:'space',documentId:'doc'},verifiedSurfaceId:'surface',activationGeneration:'1',windows:new Map([['plan',{getRevisionSnapshot:()=>1}]]),actions:box}};
  const pending: any[] = [];
  const original = structuredClone(first);
  const submit = capture.capturePaintedWindowDispatchV1((action: any) => pending.push(action), 'plan', withPaint ? original : undefined);
  submit({controllerId:'editor',action:'page',commandAddress:{commandId:'page'},args:{offset:1}});
  original.mount.incarnation = 'replacement'; original.mount.sequence = 3; original.revision = 8;
  await direct.dispatchDirectBrowserActorAction({dispatchDirectBrowserActorCommand:routed.dispatchDirectBrowserActorCommand,uiTerminologyRef:{current:'en'},directBrowserActor:actor,targetSession:{app:{}},dispatchViewState:{},action:pending[0],dispatchExtraInstances:[],inputSeq:1,inputOrigin:'user',applied:()=>({kind:'applied'}),core:{},refuse:(...args: any[])=>{throw Error(JSON.stringify(args));}});
  return box.request;
}
test('captured source reaches the request after a queued replacement', async () => {
  expect(new Ajv().compile(JSON.parse(readFileSync(new URL('./bim-action-paint.schema.json', import.meta.url), 'utf8')))(first)).toBe(true);
  expect((await route(true)).originalPaint).toEqual(first);
});
test('existing routes omit the marker', async () => {
  expect(Object.hasOwn(await route(false), 'originalPaint')).toBe(false);
});

test('forwarded stale receipt is not admitted for a same-ID remount', async () => {
  const request = await route(true);
  const receiver = new MountReceiver('s', async () => {});
  await receiver.receive(first.mount);
  expect(receiver.paint(first.mount, first.revision)).toBe(true);
  await receiver.receive({...first.mount, sequence:2, type:'close'});
  const replacement = {...first.mount, sequence:3, incarnation:'replacement'};
  await receiver.receive(replacement);
  expect(receiver.paint(replacement, first.revision)).toBe(true);
  expect(receiver.admits(request.originalPaint.mount, request.originalPaint.revision)).toBe(false);
  expect(receiver.admits(replacement, first.revision)).toBe(true);
});
