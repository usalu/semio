import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";
const generated=join(import.meta.dirname,"🗑️generated"),base=join(generated,"schedule-outline-disabled-pane-refresh-poll"),out=join(generated,"bim-pane-refresh-coordinator-poll-stage");
const sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex");
const bytes=await readFile(join(base,"review.json"));if(sha(bytes)!=="59bbadeae17534df58342e39cd1ad01083e4ea4350fccba4841ffaaedefad267")throw Error("base review changed");
const review=JSON.parse(bytes.toString()),row=review.changes.find((x:{path:string})=>x.path.endsWith("🧷️actor-reservation/🖼️surface-rendering/🟦️.ts"));
if(!row)throw Error("coordinator missing");
const original=await readFile(join(base,row.after),"utf8");if(sha(original)!==row.after)throw Error("coordinator changed");
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("source anchor changed: "+a);return s.replace(a,b)};
let source='import { invokePaneRefreshPoll, type PaneRefreshRequest } from "../🛤️poll-lanes/pane-refresh.ts";\n'+original;
source=replace(source,`  refreshPaneAfterLifecycle<Result>(
    child: DocumentBrowserActorChild, windowId: string, windowKindId: string, assertMount: () => void,
    render: (window: BrowserActorChildValue, assertCurrent: () => void) => Promise<BrowserActorChildValue>,
    observer: PaneRefreshPatchObserver, complete: () => Result,`,
`  private refreshPaneAfterLifecycle<Result>(
    child: DocumentBrowserActorChild, owner: PostEpochPaintOwner, request: PaneRefreshRequest, assertMount: () => void,
    observer: PaneRefreshPatchObserver, complete: () => Result,`);
source=replace(source,`      const roster = projectBrowserActorWindowRosterV1(hostView, session.windowKeys);
      const window = roster.find(window => window.id === windowId && window.windowKindId === windowKindId);`,
`      const roster = projectBrowserActorWindowRosterV1(hostView, session.windowKeys);
      const windowId = owner.mount.windowId, windowKindId = owner.mount.kind;
      const window = roster.find(window => window.id === windowId && window.windowKindId === windowKindId);`);
source=replace(source,'      const result = await render(this.windowVisibleEvent(lifetime, hostView, window, target.bodyKey), assertCurrent);',
'      const result = await invokePaneRefreshPoll(this.hub.lanes, child, request, this.windowVisibleEvent(lifetime, hostView, window, target.bodyKey), owner, assertCurrent, session.abort.signal);');
source=replace(source,`    refreshId: bigint,
    render: (request: BrowserActorChildValue, window: BrowserActorChildValue, assertCurrent: () => void) => Promise<BrowserActorChildValue>,
  ): Promise<MountPaintChallengeV1 | null> {`,
`    refreshId: bigint,
  ): Promise<MountPaintChallengeV1 | null> {`);
source=replace(source,'refreshId < 1n || refreshId > 0xffffffffffffffffn ||','refreshId < 1n || refreshId > BigInt(Number.MAX_SAFE_INTEGER) ||');
source=replace(source,'return await this.refreshPaneAfterLifecycle(child, owner.mount.windowId, owner.mount.kind, () => {','return await this.refreshPaneAfterLifecycle(child, owner, request, () => {');
source=replace(source,'      }, (window, current) => render(request, window, current), {','      }, {');
new Bun.Transpiler({loader:"ts"}).transformSync(source);
const after=sha(source);await mkdir(out,{recursive:true});await writeFile(join(out,after),source);
const manifest=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(bytes),changes:[{path:row.path,before:row.after,after,source:"object",stage:"host"}]},null,2)+"\n";
await writeFile(join(out,"review.json"),manifest);console.log(JSON.stringify({reviewSha256:sha(manifest),path:row.path,after}));
