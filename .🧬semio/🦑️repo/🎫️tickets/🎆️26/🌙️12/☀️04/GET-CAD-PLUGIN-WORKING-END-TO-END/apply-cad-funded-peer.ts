import { lstatSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { claim, files, readPeer, sha, storage } from "./read-cad-funded-peer";

const added = [
  "c81f589d9d491ec6570f67343eed766e43b62a2afcf946fed89e63162080b39d",
  "57a8d71df3878e215baf27484d010ddcaec9baa7baeb707213c4d9abf8da4558",
  "e06920256142a4d93985e43df3d0b6f31922dd56480abcdd57c54c0ddf360c64",
  "17e02a39a5ad0ec04490c97823a5df66ceb6d5878f9f3624f16de9916cb73ad5",
  "73a75abc031d3de068e453850f2cdc80d8dec53a60248dc2fb3ddaddcde384ce",
  "f02315f3246ec72d1330226372f53273746642b0f039b3977726e15ef1f5ef1b",
  "09ccb370a552ff5d364a7de4ae57722105cbcc01e2ad6ea1750c42152ecee709",
];
const pairs: { file: string; local: string | null; peer: string }[] = [
  ...files.map((file, index) => ({ file, local: null, peer: added[index] })),
  { file: claim, local: "cd24ba7064fc1cd9567fea47d1d390af28f0ad7ba5fc78d6a10c68a753aa7b61", peer: "7fec90bcbe89beeb72599f68882e0daff9d1a85c21245627a9cba61a85fac746" },
  { file: "🟦️.ts", local: "c5373573642caa76887c310bc0a1a0ae18388141b576fd327199f4182e0342cb", peer: "436bb8f4c7decefd6b22d89202da2b36565e17e159e452925fc645b15f07f926" },
];

function localDigest(file: string): string | null {
  const stat = lstatSync(file, { throwIfNoEntry: false });
  if (!stat) return null;
  if (!stat.isFile() || stat.isSymbolicLink()) throw new Error("Expected a regular source file: " + file);
  return sha(readFileSync(file));
}

const incoming = readPeer(pairs.map(pair => pair.file));
for (const pair of pairs) {
  const file = storage + pair.file;
  const bytes = incoming.get(pair.file);
  const local = localDigest(file);
  if (!bytes || sha(bytes) !== pair.peer || local !== pair.local && local !== pair.peer) {
    throw new Error("Source changed since funded retirement review: " + pair.file);
  }
  for (let parent = dirname(file); parent !== "."; parent = dirname(parent)) {
    const stat = lstatSync(parent, { throwIfNoEntry: false });
    if (stat && (!stat.isDirectory() || stat.isSymbolicLink())) throw new Error("Unsafe funded retirement source parent: " + parent);
  }
}

for (const pair of pairs) {
  const file = storage + pair.file;
  const local = localDigest(file);
  if (local === pair.peer) continue;
  if (local !== pair.local) throw new Error("Local source changed during funded retirement delivery: " + pair.file);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, incoming.get(pair.file)!, { flag: local === null ? "wx" : "w" });
  if (localDigest(file) !== pair.peer) throw new Error("Funded retirement source delivery did not match: " + pair.file);
  console.log(JSON.stringify({ file: pair.file, sha256: pair.peer }));
}
