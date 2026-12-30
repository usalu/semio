import { createHash } from "node:crypto";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, normalize } from "node:path";

const [firstRun, secondRun, ...paths] = Bun.argv.slice(2);
if (!firstRun || !secondRun || firstRun === secondRun || !paths.length) throw Error("Provide two different gate runs and the exact missing source paths");
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
type GateRow = { path: string; bytes: number; sha256: string; base64: string };
const peers = await Promise.all([firstRun, secondRun].map(async (run) => {
  if (!/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/.test(run)) throw Error(`Invalid gate run ${run}`);
  const log = await Bun.file(`.cache/f/runs/${run}/output.log`).text();
  const line = log.split("\n").find((row) => row.startsWith('{"ok":true,"verb":"read"'));
  if (!line) throw Error(`No successful read from ${run}`);
  const response = JSON.parse(line) as { target: string; result: { rows: GateRow[] } };
  return { target: response.target, rows: new Map(response.result.rows.map((row) => [row.path, row])) };
}));
if (peers[0]!.target === peers[1]!.target) throw Error("Gate reads must come from distinct replicas");
const verified = paths.map((path) => {
  if (isAbsolute(path) || normalize(path) !== path || !path.startsWith("🧰️framework/") || !/\.(ts|rs|json)$/u.test(path) || [...path].length > 256) throw Error(`Invalid source path ${path}`);
  const [first, second] = peers.map(({ rows }) => rows.get(path));
  if (!first?.base64 || first.sha256 !== second?.sha256 || first.base64 !== second.base64) throw Error(`Replicas disagree for ${path}`);
  const bytes = Buffer.from(first.base64, "base64");
  if (bytes.length !== first.bytes || hash(bytes) !== first.sha256) throw Error(`Invalid received bytes for ${path}`);
  return { path, bytes, sha: first.sha256 };
});
for (const { path, bytes, sha } of verified) {
  await mkdir(dirname(path), { recursive: true });
  try {
    await writeFile(path, bytes, { flag: "wx" });
    console.log("Restored", bytes.length, sha, path);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    const local = hash(await Bun.file(path).bytes());
    console.log(local === sha ? "Already matches" : "Concurrent source retained", local, path);
  }
}
