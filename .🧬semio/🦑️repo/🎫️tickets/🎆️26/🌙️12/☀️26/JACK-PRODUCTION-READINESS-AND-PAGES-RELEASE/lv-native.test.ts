import {existsSync} from "node:fs";
import {dirname,relative,resolve,isAbsolute,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
const stage=join(import.meta.dir,"🗑️generated/lv/tree"),workspace=resolve(import.meta.dir,"../../../../../../..");
Bun.plugin({name:"lv-live-overlay",setup(builder){builder.onResolve({filter:/^(?:file:|[./])/u},args=>{const requested=args.path.startsWith("file:")?fileURLToPath(args.path):resolve(dirname(args.importer),args.path),rel=relative(stage,requested);if(!rel||rel===".."||rel.startsWith("../")||isAbsolute(rel))return;if(existsSync(requested))return {path:requested};const live=join(workspace,rel);if(existsSync(live))return {path:live};});}});
await import(pathToFileURL(join(stage,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🧪️tests/native.test.ts")).href);
