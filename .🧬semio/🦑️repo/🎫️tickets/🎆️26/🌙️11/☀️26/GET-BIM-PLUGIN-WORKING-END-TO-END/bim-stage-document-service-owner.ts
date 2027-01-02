import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {join} from "node:path";
const g=join(import.meta.dirname,"🗑️generated"),stage=join(g,"bim-document-service-owner-stage"),source=JSON.parse(readFileSync(join(g,"bim-candidate-source-1625.json"),"utf8"));
const hash=(x:string|Uint8Array)=>Bun.SHA256.hash(x,"hex"),parent=readFileSync(join(g,"bim-preview-interaction-a7ab7eecff462bb956e0.json"));
if(hash(parent)!=="a7ab7eecff462bb956e055c7f39904a4a688e9af8a44e6ba2a2299d9cd891bc2")throw Error("parent");
const registry="🧰️framework/🔨️modules/💡️inference/🔌️service/🟦️.ts",gis="✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/💡️inference/👷️worker/🟦️.ts";
for(const path of [registry,gis])if(JSON.parse(parent.toString()).changes.some((x:{path:string})=>x.path===path))throw Error("overlap "+path);
let r=readFileSync(join(source.root,registry),"utf8"),d=readFileSync(join(source.root,gis),"utf8");
const beforeR=hash(r),beforeD=hash(d);
if(beforeR!=="39f79cf9837e671323f42154632e7d888a8a881e3d2af82c3de1ba79f445e612"||beforeD!=="12c6676c4074b424e7383c6005a3d8ceddebbb55a9baa69cf673c61d1ea7a279")throw Error("preimage");
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a);return s.replace(a,b)};
r=replace(r,"  documentClosed(runtimeKey: string): void;","  documentClosed(runtimeKey: string): void;\n  documentClosedExact?(context: Context): boolean;");
r=replace(r,"  private readonly drivers = new Map<string, InstalledServiceDriverV1<Context>>();","  private readonly drivers = new Map<string, InstalledServiceDriverV1<Context>>();\n  private revision = 0n;");
r=replace(r,"    this.drivers.set(key, driver);\n    return () => { if (this.drivers.get(key) !== driver) return; this.drivers.delete(key); driver.retire(); };","    this.drivers.set(key, driver); this.revision++;\n    return () => { if (this.drivers.get(key) !== driver) return; this.drivers.delete(key); this.revision++; driver.retire(); };");
const anchor="  documentClosed(runtimeKey: string): void { for (const driver of this.drivers.values()) driver.documentClosed(runtimeKey); }";
const method=`
  /** 🧷️ Requests exact owner cleanup without asserting a terminal retirement. */
  documentClosedExact(context: Context, stillCurrent: () => boolean): "quiescent" | "pending" | "stale" | "unsupported" | "failed" {
    try {
      if (!stillCurrent()) return "stale";
      const revision = this.revision, entries = [...this.drivers.entries()];
      if (entries.length > 1) return "unsupported";
      const data = (driver: InstalledServiceDriverV1<Context>, key: string): unknown => { const descriptor = Object.getOwnPropertyDescriptor(driver, key); return descriptor && Object.hasOwn(descriptor, "value") ? descriptor.value : undefined; };
      const methods = entries.map(([, driver]) => data(driver, "documentClosedExact")), identities = entries.map(([, driver]) => [data(driver, "owner"), data(driver, "serviceId")] as const);
      if (!stillCurrent() || revision !== this.revision) return "stale";
      if (methods.some(method => typeof method !== "function") || identities.some(([owner, service]) => typeof owner !== "string" || typeof service !== "string")) return "unsupported";
      for (let i=0;i<entries.length;i++) {
        const [key, driver] = entries[i]!;
        if (!stillCurrent() || revision !== this.revision || this.drivers.get(key) !== driver || data(driver, "documentClosedExact") !== methods[i] || data(driver, "owner") !== identities[i]![0] || data(driver, "serviceId") !== identities[i]![1]) return "stale";
        const result = (methods[i] as (this: InstalledServiceDriverV1<Context>, value: Context) => unknown).call(driver, context);
        if (!stillCurrent() || revision !== this.revision || this.drivers.get(key) !== driver || data(driver, "documentClosedExact") !== methods[i] || data(driver, "owner") !== identities[i]![0] || data(driver, "serviceId") !== identities[i]![1]) return "stale";
        if (result !== true) return result === false ? "pending" : "failed";
      }
      return "quiescent";
    } catch { return "failed"; }
  }`;
r=replace(r,anchor,anchor+method);
const gisAnchor="    documentRebootstrapped({ state }: {state: ArtifactState})";
const gisMethod=`    documentClosedExact({ state }: {state: ArtifactState}): boolean {
      const port = ctx.state.inferencePort, undo = ctx.state.inferenceApprovalUndoOwner;
      const matches = (value: {scope: DocumentScope; clientInstanceId: string} | null) => value !== null && value.clientInstanceId === state.openClientInstanceId && documentRuntimeKeyV1({kind:"hub", dataClass:"persistedShared", ...value.scope}) === state.runtimeKey;
      if (port !== null && matches(port) && ctx.state.inferencePort === port) closeInferencePort(ctx, port.operationEpoch);
      if (undo !== null && matches(undo) && ctx.state.inferenceApprovalUndoOwner === undo) retireInferenceApprovalUndo(ctx, undo);
      return !matches(ctx.state.inferencePort) && !matches(ctx.state.inferenceApprovalUndoOwner);
    },
`;
d=replace(d,gisAnchor,gisMethod+gisAnchor);
mkdirSync(stage,{recursive:true});const changes=[];for(const [path,before,body] of [[registry,beforeR,r],[gis,beforeD,d]]){const after=hash(body);writeFileSync(join(stage,after),body);changes.push({path,before,after,source:"object"})}
const review=JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes},null,2)+"\n";
writeFileSync(join(stage,"review.json"),review);console.log(JSON.stringify({parent:hash(parent),review:hash(review),changes}));
