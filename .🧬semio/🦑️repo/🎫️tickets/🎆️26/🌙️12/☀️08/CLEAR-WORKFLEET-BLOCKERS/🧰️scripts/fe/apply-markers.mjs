import {spawnSync} from "node:child_process";
import {ensureFixedImageMarkersV1} from "../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🖼️fixed-images/🟨️.mjs";
const root=process.argv[2],table=spawnSync("/sbin/mount",[],{encoding:"utf8"}).stdout;
const mounts=[...table.matchAll(/^\S+ on (.+) \(apfs[^)]*\)$/gmu)].map(row=>row[1]).filter(path=>path.startsWith(root+"/.cache/")&&/\/m$/u.test(path));
for(const mount of mounts)console.log(mount.slice(root.length+1),JSON.stringify(ensureFixedImageMarkersV1(mount)));
console.log("mounts",mounts.length);
