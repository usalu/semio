import { resolve } from "node:path";

const [cargo, mode = "check", platform] = process.argv.slice(2);
if (!cargo) throw Error("Pass the pinned Cargo executable");
if (!["check", "online", "refresh"].includes(mode)) throw Error("Choose check, online or refresh");
const root = resolve(import.meta.dir, "../../../../../../..");
const artifacts = "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts";
const refresh = mode === "refresh";
const selected = ["🖼️bitmap", "🔲️grid2d", "🧊️3d", ...(refresh ? [] : ["◻️2d", "🧱️grid3d"])];
const policy = refresh ? ["--offline"] : mode === "online" ? ["--locked"] : ["--locked", "--offline"];
const target = platform === undefined ? [] : ["--filter-platform", platform];
const results = [];
for (const artifact of selected) {
  const command = Bun.spawnSync(
    [cargo, "metadata", ...policy, ...target, "--format-version", "1", "--manifest-path", `${artifacts}/${artifact}/Cargo.toml`],
    { cwd: root, stdout: "ignore", stderr: "pipe" },
  );
  const diagnostic = command.stderr.toString();
  const status = command.exitCode === 0 ? "resolved" : /cannot update the lock file.*--locked|needs to be updated/u.test(diagnostic) ? "stale-lock" : "unresolved";
  results.push({ artifact, status, diagnostic: diagnostic.split("\n").filter(line => /^(error:|help:| +Adding)/u.test(line)).join("\n") });
}
console.log(JSON.stringify(results, null, 2));
if (results.some(result => result.status !== "resolved")) process.exitCode = 1;
