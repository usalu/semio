import {resolve} from "node:path";
const root=process.env.SEMIO_TEST_ROOT!,implementation=process.env.SEMIO_TEST_IMPLEMENTATION!,path=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/⌨️command/🌐️host/🟨️.mjs"),{runHostCommandV1}=await import(path);
process.exitCode=await runHostCommandV1({args:["start","--output=json"],languages:["en"],implementation,command:[process.execPath],environment:process.env,cwd:root,probe:async()=>({state:"allowed"}),runForeground:async()=>1});
