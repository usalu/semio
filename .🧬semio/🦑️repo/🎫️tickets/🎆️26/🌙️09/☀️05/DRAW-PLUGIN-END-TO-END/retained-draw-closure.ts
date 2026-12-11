/** 🧭️ Checks the persisted Draw session against the playground closure owner. */
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
const digest="0493f01b9a5994a7f8deacf2c99aead97f0ecbdd504ba3f49fbe8c9e73b92a4e";
const root=resolve(`.cache/b/p/m/c/${digest}/browser/prototype`),session=join(root,"sessions/draw");
process.env.SEMIO_PLUGIN_CATALOG=session;
const {playgroundComponentClosureV1}=await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts"));
const {PLAYGROUND_SESSION}=await import(join(session,"🎮️playground-session/🟦️.ts"));
const activation=JSON.parse(readFileSync(join(root,"runtime/react/draw/activation/🔣️receipt.json"),"utf8"));
const boot=[...playgroundComponentClosureV1("draw","boot")].sort(),full=[...playgroundComponentClosureV1("draw","full")].sort(),staged=PLAYGROUND_SESSION.plugins.map((x:{pluginId:string})=>x.pluginId).sort(),active=activation.plugins.map((x:{pluginId:string})=>x.pluginId).sort();
if(JSON.stringify(boot)!==JSON.stringify(full)||JSON.stringify(full)!==JSON.stringify(staged)||JSON.stringify(staged)!==JSON.stringify(active))throw Error(JSON.stringify({boot,full,staged,active}));
console.log(JSON.stringify({digest,boot,full,staged,active}));
