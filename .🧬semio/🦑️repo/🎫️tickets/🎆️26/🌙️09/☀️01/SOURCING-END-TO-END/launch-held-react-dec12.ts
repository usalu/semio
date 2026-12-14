import {mkdirSync} from "node:fs";
import {join} from "node:path";
import {runLifecycle} from "./retained-lifecycle.ts";

const out=join(import.meta.dir,"🗑️generated","react-held-5f12-retry-dec12");
mkdirSync(out,{mode:0o700});
const cut="5f12a533bfece42248b41697355de5ac01071777a30562b7c2339c2a54aa4047";
const owner={command:"repo",args:["tools","exec","--light","bun","--",join(import.meta.dir,"held-react-entry-dec12.ts"),"run"],env:{...process.env,SEMIO_BUILD_MODE:"prototype",SEMIO_OFFLOAD:"never"}};
const watcher=(pid:number)=>({command:"repo",args:["tools","exec","--light","bun","--",join(import.meta.dir,"await-managed-sourcing.ts"),String(pid),cut],env:{...process.env,SOURCING_HELD_CODE:"1"}});
process.exit(await runLifecycle(owner,watcher,out));
