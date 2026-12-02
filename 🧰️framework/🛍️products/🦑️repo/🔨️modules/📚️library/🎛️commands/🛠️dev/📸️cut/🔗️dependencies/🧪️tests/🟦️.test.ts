import {test,expect} from "bun:test";
import Ajv from "ajv";
import {createRequire} from "node:module";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {landBindDependenciesV1} from "../../../../../🏗️build/🚉️land/🪟️overlay/🟦️.ts";
import {requirePinnedWorkspaceBindingsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {materializePlaygroundSourceOverlayV1} from "../../🪟️overlay/🟦️.ts";
import {withOwnedPlaygroundSourceCutV1} from "../../🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../🏗️build/📥️caller/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "@semio-tech/process/routing";

test("workspace package bindings stay in the captured overlay",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);const independent=createRequire(import.meta.url)("resolve") as {sync:(name:string,options:{basedir:string})=>string};
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});
 for(const row of fixture.cases){const directory=mkdtempSync(join(base,"bind-")),live=join(directory,"live"),overlay=join(directory,"overlay");try{mkdirSync(join(live,"packages","one"),{recursive:true});mkdirSync(join(live,"node_modules","@fixture"),{recursive:true});mkdirSync(overlay,{recursive:true});writeFileSync(join(live,"packages","one","package.json"),'{"name":"@fixture/one","main":"index.js"}');writeFileSync(join(live,"packages","one","index.js"),"module.exports='live'");symlinkSync(join(live,"packages","one"),join(live,"node_modules","@fixture","one"),"junction");if(row.captured){mkdirSync(join(overlay,"packages","one"),{recursive:true});writeFileSync(join(overlay,"packages","one","package.json"),'{"name":"@fixture/one","main":"index.js"}');writeFileSync(join(overlay,"packages","one","index.js"),"module.exports='cut'");}if(row.bind)landBindDependenciesV1(live,overlay);else symlinkSync(join(live,"node_modules"),join(overlay,"node_modules"),"junction");let accepted=true;try{requirePinnedWorkspaceBindingsV1(live,overlay);}catch{accepted=false;}expect(accepted,row.name).toBe(row.accepted);const resolved=independent.sync("@fixture/one",{basedir:overlay});expect(readFileSync(resolved,"utf8")).toBe(row.accepted?"module.exports='cut'":"module.exports='live'");}finally{rmSync(directory,{recursive:true,force:true});}}
});

test("copied source overlay resolves a captured package and cleans up",async()=>{
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});const directory=mkdtempSync(join(base,"bind-")),live=join(directory,"live"),overlay=join(directory,"overlay"),argv=["dev","playground","s","react","prototype"];
 try{mkdirSync(join(live,"packages","one"),{recursive:true});mkdirSync(join(live,"node_modules","@fixture"),{recursive:true});writeFileSync(join(live,"packages","one","package.json"),'{"name":"@fixture/one","main":"index.js"}');writeFileSync(join(live,"packages","one","index.js"),"module.exports='captured'");symlinkSync(join(live,"packages","one"),join(live,"node_modules","@fixture","one"),"junction");const capabilities=createNativeBuildCallerCapabilitiesV1(live,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:cut-copy",maximumElapsedMilliseconds:10000},capabilities,Date.now()),async original=>withOwnedPlaygroundSourceCutV1(live,original,argv,async(cut,control)=>{writeFileSync(join(live,"packages","one","index.js"),"module.exports='live'");await materializePlaygroundSourceOverlayV1(live,cut.sourceRoot,cut.sourceDigest,overlay,control);const independent=createRequire(import.meta.url)("resolve") as {sync:(name:string,options:{basedir:string})=>string};expect(readFileSync(independent.sync("@fixture/one",{basedir:overlay}),"utf8")).toBe("module.exports='captured'");}));}finally{rmSync(directory,{recursive:true,force:true});}expect(existsSync(overlay)).toBe(false);
});
