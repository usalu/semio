import {plugin} from "bun";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const stage=resolve(import.meta.dir,"🗑️generated/zbp-replica-retention"), rows=JSON.parse(readFileSync(stage+"/updates.json","utf8"));
const overlays=new Map(rows.map(([path]:[string])=>[resolve(path),stage+"/tree/"+path]));
plugin({name:"retention-stage",setup(build){build.onLoad({filter:/disk-recovery.*\.ts$/},args=>({contents:readFileSync((process.env.REPLICA_RETENTION_BASELINE === "1" && args.path.includes("🔌️real/")) ? args.path : (overlays.get(args.path)??args.path),"utf8"),loader:"ts"}));}});
