import {test,expect} from "bun:test";
import {existsSync} from "node:fs";
import {resolve,dirname,join,relative,isAbsolute} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
const workspace=process.cwd(),stage=join(import.meta.dir,"🗑️generated/mc/tree");
Bun.plugin({name:"mc-preview",setup(builder){builder.onResolve({filter:/^(?:file:|[./])/u},args=>{const requested=args.path.startsWith("file:")?fileURLToPath(args.path):resolve(dirname(args.importer),args.path);let rel=relative(workspace,requested),fromStage=relative(stage,requested);if(fromStage&&fromStage!==".."&&!fromStage.startsWith("../")&&!isAbsolute(fromStage))rel=fromStage;if(!rel||rel===".."||rel.startsWith("../")||isAbsolute(rel))return;const candidate=join(stage,rel);if(existsSync(candidate))return {path:candidate};const live=join(workspace,rel);if(existsSync(live))return {path:live};});}});
test("preview Wasm owner imports without executing its router",async()=>{const module=await import(pathToFileURL(join(stage,"✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🔨️modules/🧠️lsp/📦️packages/🦀️rust/📜️script.ts")).href);const {BundleScript}=await import(pathToFileURL(join(workspace,"🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts")).href);expect(typeof module.WasmScript).toBe("function");expect(module.WasmScript.prototype instanceof BundleScript).toBe(true);});
