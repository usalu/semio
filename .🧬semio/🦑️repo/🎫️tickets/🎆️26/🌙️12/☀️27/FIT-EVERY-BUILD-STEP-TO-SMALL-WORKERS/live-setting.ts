/** 🐏️ Prints the environment live gives every process that reads the graph, as `NAME=value` rows for `env`, taken from live's own function. usage, from the checkout root: live-setting.ts */
const{graphChildEnvironmentV1}=await import(process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🐏️child-environment/🟨️.mjs");
console.log(Object.entries(graphChildEnvironmentV1()).map(([name,value])=>name+"="+value).join("\n"));
export{};
