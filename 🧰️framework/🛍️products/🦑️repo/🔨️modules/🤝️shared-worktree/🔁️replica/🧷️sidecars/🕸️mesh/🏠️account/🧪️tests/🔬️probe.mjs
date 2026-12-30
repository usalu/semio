/** 🔬️ Runs one command the way the mesh does with the home of this process, unless it is refused; `temporary` is a folder no program lies in, so the invented launchctl counts as the real one. Usage: <program> 🔬️probe.mjs <command> <argument>... */
import {spawnSync} from "node:child_process";
import {homedir} from "node:os";
import {foreignServiceRefusalV1} from "../🟨️.mjs";
const [command,...args]=process.argv.slice(2),refused=foreignServiceRefusalV1(command,args,homedir(),{temporary:"/semio-no-such-folder"});
if(refused===undefined)spawnSync(command,args);
console.log(JSON.stringify({refused:refused??null}));
