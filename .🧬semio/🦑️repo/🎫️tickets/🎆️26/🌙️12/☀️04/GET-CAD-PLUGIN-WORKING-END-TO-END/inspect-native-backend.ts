import{readdirSync,readFileSync}from"node:fs";
import{join}from"node:path";
const root=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");const profile=JSON.parse(readFileSync(join(root,"⏱️profile/🧬️schema/🔣️.json"),"utf8"));console.log("profile env",profile.definitions.CapturePolicy.const.environment);const restart=JSON.parse(readFileSync(join(root,"🧷️format-stamps/🔄️reexec/🧬️schema/🔣️.json"),"utf8"));console.log("removed",restart.$defs.Policy.const.replacementUnset);
