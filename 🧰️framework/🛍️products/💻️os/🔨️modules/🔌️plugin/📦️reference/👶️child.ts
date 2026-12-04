import { receiveOrOpenScriptProcessInvocationV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { PluginReferenceScript } from "./🟦️.ts";

const [plugin, flag, catalog, ...extra]=process.argv.slice(2);
if(!plugin||flag!=="--catalog"||!catalog||extra.length)throw Error("Expected plugin and catalog");
process.env.SEMIO_PLUGIN_CATALOG=catalog;
await receiveOrOpenScriptProcessInvocationV1(process.env,"reference-child",original=>new PluginReferenceScript(process.cwd(),process.cwd(),original).run([plugin]));
