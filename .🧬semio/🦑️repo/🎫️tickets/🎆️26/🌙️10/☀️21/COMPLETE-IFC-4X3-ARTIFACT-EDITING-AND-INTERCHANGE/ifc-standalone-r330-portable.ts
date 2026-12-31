/** 📦 Composes targeted geometry previews and consistent shell navigation. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import * as cap from "./ifc-cap-panel-portable.ts";
import * as demand from "./ifc-demand-candidate.ts";
import * as navigation from "./ifc-offline-shell-consistent-navigation-preview.ts";
import {applyCapPanelApp,applyCapPanelHtml} from "./ifc-cap-panel-portable.ts";
import {demandApp} from "./ifc-demand-transport-portable.ts";
import {announceOfflineUpdateInMarkup} from "./ifc-offline-update-status-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const app=join(directory,"app.ts"),html=join(directory,"index.html");
const digest=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
for(const [file,pin] of [
  ["ifc-cap-panel-portable.ts","3181ab8ff1db2efc2f12e683b6bebc1c6749857b0c40627ac7d49a8472b79879"],
  ["ifc-demand-candidate.ts","8dd5570afe8de5fbae45e487ab5adff6cd92ab390a3a9c00c588f543e7b89e47"],
  ["ifc-demand-transport-portable.ts","2ec098a961583aeb97c31841d3acffea5973e27d67e026b22ea10d13059365c3"],
  ["ifc-demand-geometry-portable.ts","09449c4fc8fbc2b18c5091a19751a57e0441c3ca512c689c225232a9d42b16ef"],
] as const)assert.equal(digest(readFileSync(new URL("./"+file,import.meta.url))),pin,file);

const planned=new Map<string,string|null>();
export const updates=new Map<string,string>();
for(const part of [cap,demand,navigation]){
  for(const entry of part.plan){
    const file=resolve(entry.file),before=existsSync(file)?digest(readFileSync(file)):null;
    assert.equal(before,entry.before,file);
    assert.ok(updates.get(file)===undefined||file===app||file===html,"Overlapping sources "+file);
    planned.set(file,entry.before);
  }
  for(const [file,source] of part.updates)updates.set(file,source);
}
updates.set(app,applyCapPanelApp(demandApp(readFileSync(app,"utf8"))));
const markup=announceOfflineUpdateInMarkup(applyCapPanelHtml(readFileSync(html,"utf8")));
const style="    </style>";
assert.equal(markup.split(style).length,2);
updates.set(html,markup.replace(style,'      #advanced-cap-canvas { width: min(100%, 15rem); height: auto; aspect-ratio: 1; touch-action: auto; }\n'+style));

export const plan=[...updates].map(([file,source])=>{
  assert.ok(planned.has(file),file);
  return {file:relative(process.cwd(),file).replaceAll("\\","/"),before:planned.get(file)!,after:digest(source),bytes:Buffer.byteLength(source)};
});
if(import.meta.main)await standaloneReleaseCommand({
  app,html,build:join(directory,"build.ts"),scope:"ifc-standalone-targeted-previews-and-consistent-shell",updates,plan,
  planFile:"ifc-standalone-r330-plan.json",
});
