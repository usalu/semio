const query = "landOverlayVolumeMarkedV1|landOverlayVolumePathsV1|observeOverlayBackingV1|verifyOverlayBackingV1|checkout-snapshot/💽️volume";
const search = Bun.spawnSync(["rg", "-n", "--max-count", "8", "--glob", "*.ts", "--glob", "*.mjs", query, "🧰️framework"], {stderr:"inherit"});
if (search.exitCode !== 0 && search.exitCode !== 1) process.exit(search.exitCode ?? 1);
for (const line of search.stdout.toString().split("\n").slice(0, 28)) if (line) console.log(line.slice(0, 380));
