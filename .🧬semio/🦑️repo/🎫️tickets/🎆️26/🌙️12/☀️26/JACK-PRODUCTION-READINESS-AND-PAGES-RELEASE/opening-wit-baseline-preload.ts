import "./opening-q4-preload";
import {mkdirSync} from "node:fs";
import {join} from "node:path";
const sink=join(import.meta.dirname,"🗑️generated","baseline-wit");mkdirSync(sink,{recursive:true});process.env.TMPDIR=sink;process.env.TMP=sink;process.env.TEMP=sink;process.env.SEMIO_TEST_ARTIFACT_DIR=sink;
if(!(globalThis as any).self?.location)Object.defineProperty((globalThis as any).self,"location",{value:{href:"https://site.invalid/shard.js"},configurable:true});
