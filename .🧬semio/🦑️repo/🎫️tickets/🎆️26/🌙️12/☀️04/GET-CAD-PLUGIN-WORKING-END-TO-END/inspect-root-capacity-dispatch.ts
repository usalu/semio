const base="🧰️framework/🛍️products/🦑️repo/🔨️modules";
const s=Bun.spawnSync(["rg","-n","-F","-g","*.ts","-g","!**/🧪️tests/**","-e","runWorkspaceScriptMain(","-e","withRootCommandCapacityV1(",base],{stderr:"inherit"});
if(s.exitCode!==0&&s.exitCode!==1)process.exit(s.exitCode??1);
for(const line of s.stdout.toString().split("\n").slice(0,30)) if(line)console.log(line.slice(0,500));
