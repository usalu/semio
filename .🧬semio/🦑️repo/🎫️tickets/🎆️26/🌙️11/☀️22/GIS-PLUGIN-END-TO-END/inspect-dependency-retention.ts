import { readdirSync, readFileSync, readlinkSync, lstatSync } from "node:fs";
import { resolve } from "node:path";
const root = "/Users/ueli/Documents/semio";
const base = `${root}/.cache/b/p/m/.gis-current/b/d/m`;
for (const file of readdirSync(`${base}/pointer`)) {
  const pointer = JSON.parse(readFileSync(`${base}/pointer/${file}`, "utf8"));
  console.log(JSON.stringify({ file, scope: pointer.scope, generation: pointer.generation, bytes: pointer.bytes, retired: pointer.retired }));
  const receiptName = readdirSync(`${base}/generation`).find(name => name.startsWith(`${file.slice(0, 16)}.`) && name.endsWith(".receipt.json"));
  if (receiptName) {
    const receipt = JSON.parse(readFileSync(`${base}/generation/${receiptName}`, "utf8"));
    const profiles = receipt.inputs.flatMap((input: any) => input.sources.filter((source: any) => source.path.endsWith("package.json") && source.profileSha256).map((source: any) => ({ path: source.path, profile: source.profileSha256 })));
    console.log(JSON.stringify({ receipt: receiptName, scope: receipt.scope, runtime: receipt.runtime, required: receipt.required, profiles: profiles.length, scopeProfile: profiles.find((row: any) => row.path === `w:${pointer.scope === "." ? "" : `${pointer.scope}/`}package.json`) }));
  }
}
for (const file of readdirSync(`${base}/consumer`)) {
  const consumer = JSON.parse(readFileSync(`${base}/consumer/${file}`, "utf8"));
  for (const row of consumer.rows) {
    let matching = 0, missing = 0, other = 0;
    for (const link of row.links) try {
      const path = resolve(consumer.root, link);
      if (lstatSync(path).isSymbolicLink() && resolve(path, "..", readlinkSync(path)).includes(`/j/${row.generation.slice(0, 20)}/`)) matching++;
      else other++;
    } catch { missing++; }
    console.log(JSON.stringify({ consumer: file, root: consumer.root, scope: row.scope, generation: row.generation, links: row.links.length, matching, missing, other }));
  }
}
