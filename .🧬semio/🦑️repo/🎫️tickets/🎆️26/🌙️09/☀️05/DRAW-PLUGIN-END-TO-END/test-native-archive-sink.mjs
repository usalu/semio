import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import equal from "lodash/isEqual.js";
const root=dirname(fileURLToPath(import.meta.url));const f=await Bun.file(join(root,"native-archive-sink-law.json")).json();if(!equal(f.cases,["cancel","short","commit"]))throw Error("sink law");const c=Bun.spawn(["repo","tools","exec","--light","python","--",join(root,"test-native-archive-sink.py")],{env:{...process.env,ARCHIVE_SINK_PATH:join(root,"🗑️generated/native-archive-sink-output"),ARCHIVE_SINK_ORIGINAL:f.original,ARCHIVE_SINK_COMMITTED:f.committed},stdout:"inherit",stderr:"inherit"});process.exit(await c.exited);
