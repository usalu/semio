import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const t=dirname(fileURLToPath(import.meta.url));
const names=["cold-authority-owner.DRAFT.patch","cold-authority-registry.DRAFT.patch","cold-archive-active.DRAFT.patch","cold-archive-hook.DRAFT.patch","cold-archive-emitter.DRAFT.patch"];
const args=["tools","exec","--light","python","--",join(t,"🗑️generated/check-cold-live-graph.py"),join(t,"🗑️generated/performance-dec10/draw-remaining-native.json"),".cache/b/r/m/u/l/pf4b90",join(t,"🗑️generated/cold-active-graph"),(process.argv[2]||"semio_plugin_instance_ladders"),...names.map(n=>join(t,n))];
const env={...process.env,DRAW_GRAPH_LIVE_CRATES:"semio_plugin_decl_views"};
process.exit(await Bun.spawn(["repo",...args],{env,stdout:"inherit",stderr:"inherit"}).exited);
