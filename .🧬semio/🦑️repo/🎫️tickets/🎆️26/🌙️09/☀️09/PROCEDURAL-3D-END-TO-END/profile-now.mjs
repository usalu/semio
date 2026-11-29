/** 🔬️ Samples every dedicated worker of a running probe for a fixed window; usage: profile-now.mjs PORT OUTDIR MS [ORIGIN] */
import { connectWorkerProfiler } from "./react-worker-profiler.mjs";
const [port, out, ms, origin = "http://127.0.0.1:6018"] = process.argv.slice(2);
const p = await connectWorkerProfiler(Number(port), out, origin, (...a) => console.log("[DEBUG] prof", ...a), "now");
p.start();
await new Promise((r) => setTimeout(r, Number(ms)));
await p.stop();
p.close();
console.log("[DEBUG] prof done");
