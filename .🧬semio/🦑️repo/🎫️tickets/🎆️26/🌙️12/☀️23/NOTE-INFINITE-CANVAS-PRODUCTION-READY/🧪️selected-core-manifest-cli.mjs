import { readFile } from "node:fs/promises";
import { inspectSelectedCore } from "./🧪️selected-core-manifest.mjs";
if (process.argv.length !== 3) throw Error("usage: bun selected-core-manifest-cli.mjs selection.json");
const request=JSON.parse(await readFile(process.argv[2],"utf8"));
const controller=new AbortController();
const abort=()=>controller.abort(Error("cancelled"));
process.once("SIGINT",abort);process.once("SIGTERM",abort);
try { const manifest=await inspectSelectedCore({...request,signal:controller.signal});process.stdout.write(JSON.stringify(manifest)+"\n"); }
finally { process.off("SIGINT",abort);process.off("SIGTERM",abort); }
