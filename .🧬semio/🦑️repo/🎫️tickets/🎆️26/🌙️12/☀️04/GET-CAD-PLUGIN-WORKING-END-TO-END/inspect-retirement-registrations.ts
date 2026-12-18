const query = "semio-framework-value-native-decoding-retirement";
const search = Bun.spawnSync(["rg", "--files-with-matches", "-F", "--glob", "Cargo.toml", "--glob", "Cargo.lock", "--glob", "📋️build-owners.json", "--glob", "*.rs", query, "."], { stderr: "inherit" });
if (search.exitCode !== 0 && search.exitCode !== 1) process.exit(search.exitCode ?? 1);
for (const line of search.stdout.toString().split("\n").slice(0, 100)) if (line) console.log(line.slice(0, 340));
