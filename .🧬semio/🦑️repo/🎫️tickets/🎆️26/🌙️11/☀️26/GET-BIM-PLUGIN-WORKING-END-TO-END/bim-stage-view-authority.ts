import assert from "node:assert/strict";
import {readFile,mkdir,writeFile,lstat} from "node:fs/promises";
import {join} from "node:path";
const g=join(import.meta.dirname,"\u{1f5d1}\uFE0Fgenerated"),stage=join(g,"bim-view-authority-stage-v3"),sha=(x:Uint8Array|string)=>Bun.SHA256.hash(x,"hex");
const reviewBytes=await readFile(join(g,"bim-spawned-release-06776a145f4f1e88c298.json"));assert.equal(sha(reviewBytes),"06776a145f4f1e88c29806ead102f4a5f954554510b58010bd0958666a600d2a");const parent=JSON.parse(reviewBytes.toString()),sourceBytes=await readFile(join(g,"bim-candidate-source-1625.json"));assert.equal(sha(sourceBytes),"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
const path="\u{1f9f0}\uFE0Fframework/\u{1f6cd}\uFE0Fproducts/\u{1f4bb}\uFE0Fos/\u{1f528}\uFE0Fmodules/\u{1f4fa}\uFE0Frenderer/\u{1f9d1}\u200D\u{1f3a8}engine/\u{1f9f1}\uFE0Felements/\u{1f3db}\uFE0FShellHost/\u{1f3ae}\uFE0Ffocus-and-input/\u2328\uFE0Fregisters-and-context-menu/view-authority.ts",frozen=join(JSON.parse(sourceBytes.toString()).root,path);assert.ok(Buffer.byteLength(frozen)<=256);assert.ok(!parent.changes.some((row:any)=>row.path===path));try{await lstat(frozen);throw Error("authority source already exists")}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error}
const code=[
 "type Session = Readonly<{pluginId:string;instanceId:number;app:Readonly<{id:string}>;viewState:object}>;",
 "type Binding = Readonly<{id:string;pluginId:string;appId:string;instanceId:number}>;",
 "type Plugin = Readonly<{pluginId:string}>;",
 "type Opening = Readonly<{session:Session;plugin:Plugin;clientInstanceId:string;scope?:Readonly<{spaceId:string;documentId:string}>;cancel:Readonly<{signal:AbortSignal}>}>;",
 "type Ref<T> = Readonly<{current:T}>;",
 "type Input<T> = Readonly<{runtimeKey:string;entry:Opening;worker:object;target:Session;openingsRef:Ref<ReadonlyMap<string,Opening>>;workerRef:Ref<object|null>;primaryRef:Ref<Session|null>;pluginsRef:Ref<readonly Readonly<{handle:Plugin;manifest:Readonly<{apps:readonly Session[\"app\"][]}>}>[]>;spawnedAppsRef:Ref<readonly Binding[]>;workspaces:Readonly<{read(binding:Binding):object|undefined}>;resolverRef:Ref<(session:Session)=>T>;resolveView:(session:Session)=>T;gate:Readonly<{busy():boolean;hasPending():boolean}>}>;",
 "",
 "/** \u{1faaa} Captures only an adopted primary or a live spawned opening; recovery and pending switches are refused. */",
 "export function publishOrderedViewWithAuthorityV1<T>(input:Input<T>,post:(view:T)=>void):boolean {",
 "  const {runtimeKey,entry,worker,target,openingsRef,workerRef,primaryRef,pluginsRef,spawnedAppsRef,workspaces,resolverRef,resolveView,gate}=input;",
 "  const original=entry.session,primary=primaryRef.current,view=target.viewState,client=entry.clientInstanceId,space=entry.scope?.spaceId,document=entry.scope?.documentId,plugin=entry.plugin;",
 "  if (!space || !document || !client || !gate || typeof gate.busy!==\"function\" || typeof gate.hasPending!==\"function\") return false;",
 "  const same = original.pluginId===target.pluginId && original.instanceId===target.instanceId && original.app===target.app;",
 "  const kind=target===primary ? \"primary\" : \"spawned\";",
 "  if (!same || (kind===\"spawned\" && target!==original)) return false;",
 "  if (kind===\"spawned\" && primary?.pluginId===target.pluginId && primary.instanceId===target.instanceId && primary.app.id===target.app.id) return false;",
 "  const matches = () => spawnedAppsRef.current.filter(row=>row.pluginId===target.pluginId && row.appId===target.app.id && row.instanceId===target.instanceId);",
 "  const rows=kind===\"spawned\" ? matches() : [];",
 "  if (kind===\"spawned\" && rows.length!==1) return false;",
 "  const binding=rows[0],workspace=binding===undefined?undefined:workspaces.read(binding);",
 "  if (kind===\"spawned\" && workspace===undefined) return false;",
 "  const current=()=>{",
 "    if (gate.busy() || gate.hasPending() || openingsRef.current.get(runtimeKey)!==entry || workerRef.current!==worker || primaryRef.current!==primary || entry.cancel.signal.aborted || entry.session!==original || entry.clientInstanceId!==client || entry.scope?.spaceId!==space || entry.scope?.documentId!==document || entry.plugin!==plugin || target.viewState!==view || resolverRef.current!==resolveView) return false;",
 "    const installed=pluginsRef.current.find(row=>row.handle.pluginId===target.pluginId);",
 "    if (installed?.handle!==plugin || installed.manifest.apps.find(app=>app.id===target.app.id)!==target.app) return false;",
 "    if (kind===\"primary\") return primaryRef.current===target;",
 "    const live=matches();return live.length===1 && live[0]!.id===binding!.id && workspaces.read(live[0]!)===workspace;",
 "  };",
 "  if (!current()) return false;",
 "  const result=resolveView(target);if(!current())return false;post(result);return true;",
 "}",
] .join("\n");
await mkdir(stage);const after=sha(code);await writeFile(join(stage,after),code,{flag:"wx"});const review={schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(reviewBytes),changes:[{path,before:null,after,source:"object",stage:"host"}]};await writeFile(join(stage,"review.json"),JSON.stringify(review,null,2)+"\n",{flag:"wx"});console.log(JSON.stringify({after,review:sha(JSON.stringify(review,null,2)+"\n"),path}));
