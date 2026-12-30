import { readFile, mkdir, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import path from "node:path";

const receipt = process.argv.find(value => /^2026\d{4}T\d+Z-/.test(value)) ?? "20261227T044056408Z-16910-guyxr4";
const text = await readFile(`.cache/f/runs/${receipt}/output.log`, "utf8");
const owners = /🗣️Interpreter|🌐️World3dHost|📐️Canvas2dHost/;
const targets = new Map();
for (const match of text.matchAll(/no file (\S+) from ([^"\n]+)/g)) {
  const [, relative, importer] = match;
  if (!owners.test(importer)) continue;
  const target = path.normalize(path.join(path.dirname(importer), relative));
  if (!owners.test(target) && !target.includes("🧹️row-action-sweep")) continue;
  targets.set(target, [...(targets.get(target) ?? []), importer]);
}
const worldSchema = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔭️scene-schema/🟦️.ts";
const paths = [...new Set([...targets.keys(), ...[...targets.values()].flat(), worldSchema])];
const readPeer = async peer => {
  const child = Bun.spawn(["repo", "fleet", "mesh", "call", peer, "read", `--input=${JSON.stringify({paths})}`, "--json"], { stdout: "pipe", stderr: "pipe" });
  const [out, err, status] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
  if (status) throw Error(`${peer} read failed: ${err}`);
  const result = JSON.parse(out);
  if (!result.ok || result.result.rest.length) throw Error(`${peer}: incomplete signed read`);
  return new Map(result.result.rows.map(row => [row.path, row]));
};
const peerNames = process.argv.filter(value => value.startsWith("g1-"));
const [server, peer] = await Promise.all((peerNames.length === 2 ? peerNames : ["g1-server", "g1-m21"]).map(readPeer));
const digest = value => createHash("sha256").update(value).digest("hex");
const local = async file => { try { return await readFile(file); } catch { return undefined; } };
for (const [target, importers] of targets) {
  if (await local(target)) { console.log("present", target); continue; }
  const a = server.get(target), b = peer.get(target);
  if (!a || !b || a.sha256 !== b.sha256) { console.log("peer-unavailable-or-disagree", target); continue; }
  const compatible = await Promise.all(importers.map(async importer => {
    const bytes = await local(importer), x = server.get(importer), y = peer.get(importer);
    return bytes && x && y && x.sha256 === y.sha256 && digest(bytes) === x.sha256;
  }));
  if (!compatible.every(Boolean)) { console.log("importer-cut-mismatch", target); continue; }
  const bytes = Buffer.from(a.base64, "base64");
  if (digest(bytes) !== a.sha256) throw Error(`Digest mismatch: ${target}`);
  if (process.argv.includes("--restore")) {
    await mkdir(path.dirname(target), {recursive:true});
    try { await writeFile(target, bytes, {flag:"wx"}); } catch (error) { if (error.code !== "EEXIST") throw error; console.log("concurrently-created", target); continue; }
    console.log("restored", target, a.sha256);
  } else console.log("eligible", target, a.sha256);
}
const schema = await local(worldSchema);
console.log("world-schema", digest(schema), server.get(worldSchema)?.sha256, peer.get(worldSchema)?.sha256);
