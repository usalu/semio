import { test, expect } from "bun:test";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/";
const law=JSON.parse(await readFile(new URL("./🧫️effect-owner-window.json",import.meta.url),"utf8"));
const file=await readFile(root+"🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts","utf8");
const found=file.match(/const isCurrentEffectOwner = useCallback\(\(owner: ReturnType<typeof captureEffectOwner>\): boolean => \{([\s\S]*?)\n  \}, \[captureDialogOrigin\]\);/);
if(!found) throw new Error("actual owner callback not found");
const source=found[1]!.replace("entry.instanceId!", "entry.instanceId");
test("current effect owner preserves window, actor and session authority",()=>{
 expect(new Ajv().validate({type:"object",required:["cases"],properties:{cases:{type:"array",minItems:6}}},law)).toBe(true);
 for(const row of law.cases){const handle={pluginId:"plugin"},session={pluginId:"plugin",instanceId:1,viewState:{}};const owner={session,plugin:handle,presentation:{},source:{},...(row.window===null?{}:{windowCurrent:()=>row.window}),browserActor:{current:()=>row.actor}};const core={shellStateRef:{current:{pluginRuntime:{session}}},loadedPluginsRef:{current:[{handle:row.plugin?handle:{pluginId:"plugin"}}]},contributorInstancesRef:{current:new Map()}};const run=new Function("owner","core","parsePanelState","captureDialogOrigin","shellEffectOwnerIsCurrentV1",source);expect(run(owner,core,()=>({spawnedApps:[]}),()=>({}),()=>row.identity),row.id).toBe(row.expected);}
});
test("owner contract exposes the originating window witness",async()=>{const source=await readFile(root+"🧩️shell-core-state/🟦️.ts","utf8");expect(source).toContain("windowCurrent?: () => boolean;");});
