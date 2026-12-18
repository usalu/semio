const base = "🧰️framework/🛍️products/🦑️repo";
const paths = Bun.spawnSync(["rg", "--files", "-g", "foreground.test.ts", "-g", "*shutdown*.ts", "-g", "*shutdown*.json", base]);
if (paths.exitCode !== 0 && paths.exitCode !== 1) process.exit(paths.exitCode ?? 1);
for (const path of paths.stdout.toString().split("\n").slice(0,20)) if (path) console.log(path);
