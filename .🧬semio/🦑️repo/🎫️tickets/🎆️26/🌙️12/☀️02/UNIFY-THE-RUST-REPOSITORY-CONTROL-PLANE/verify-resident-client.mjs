/** 🛰️ Run the JavaScript resident client against the same timed socket fixture. */
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.env.SEMIO_WORKSPACE_ROOT;
const file=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🟨️.mjs");
const {forwardCommandV1}=await import(pathToFileURL(file).href);
const stop=new AbortController();
process.once("SIGINT",()=>stop.abort());
const result=await forwardCommandV1({root,command:"run",args:["fixture:hold"],cwd:root,languages:["en"],signal:stop.signal,cap:"fixture"});
process.exitCode=result.handled?result.exit:62;
