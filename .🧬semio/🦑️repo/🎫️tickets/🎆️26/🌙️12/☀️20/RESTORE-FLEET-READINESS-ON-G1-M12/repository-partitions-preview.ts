import {lstatSync, realpathSync, statfsSync} from "node:fs";
import {join, resolve} from "node:path";
import {pathToFileURL} from "node:url";

const path = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧱️repository-partitions/🟦️.ts";
const {collectRepositoryPartitionsV1, realRepositoryPartitionsPortsV1, REPOSITORY_PARTITIONS_FLOOR_V1, REPOSITORY_PARTITIONS_POLICY_V1} =
  await import(pathToFileURL(resolve(path)).href);
const root = process.cwd();
const free = () => {
  const stat = statfsSync(root);
  return stat.bavail * stat.bsize;
};
const denied = () => { throw new Error("mutating port is disabled for this observation"); };
const real = realRepositoryPartitionsPortsV1(free);
const measured = new Map<string,{bytes:number;files:number;partial:boolean}>();
const ports = {...real,
  size: (path:string, deadline:number) => {
    const observation = real.size(path,deadline);
    measured.set(path,observation);
    return observation;
  },
  signal: denied, umount: denied, rename: denied, empty: denied, remove: denied};
const start = Date.now();
const result = await collectRepositoryPartitionsV1(root, ports, Object.freeze({
  dryRun: true, signal: new AbortController().signal, nowMs: start, deadlineMs: start + 4500,
}));
const product = REPOSITORY_PARTITIONS_POLICY_V1.partitions.find((row:{id:string}) => row.id === "products");
const productPath = join(root,REPOSITORY_PARTITIONS_POLICY_V1.nativeRoot,...product.directory);
const productReal = realpathSync(productPath);
const matches = (entry:string, root:string) => entry === root || entry.startsWith(root + "/");
const holderRows = real.open();
const mounts = real.mounts();
const details = {
  path:productPath.slice(root.length + 1), canonicalWithinCheckout:matches(productReal,root),
  physicalDirectory:lstatSync(productPath).isDirectory(), measured:measured.get(productPath),
  mounts:mounts === null ? null : mounts.filter(row => matches(row.path, productPath) || matches(row.path,productReal)).length,
  openRows:holderRows === null ? null : holderRows.filter(row => !real.self.includes(row.pid)
    && (matches(row.path,productPath) || matches(row.path,productReal))).length,
};
console.log(JSON.stringify({details,floorBytes: REPOSITORY_PARTITIONS_FLOOR_V1.floorBytes, elapsedMs: Date.now() - start,
  observedFreeBytes: free(), bytesWouldRemove: result.bytes,
  items: result.items.map(({path,reason,bytes}) => ({path,reason,bytes})),
  kept: result.kept, keptItems: result.keptItems.map(({path,reason,bytes}) => ({path,reason,bytes}))}));
