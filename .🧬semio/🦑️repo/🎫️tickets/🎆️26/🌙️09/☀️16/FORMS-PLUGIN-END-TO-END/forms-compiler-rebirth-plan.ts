import { readdirSync, statfsSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
const modules = {
  "layout": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts",
  "floor": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🛡️floor/🟦️.ts",
  "sparse": "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts",
  "reserve": "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🟦️.ts",
  "host": "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🌍️host-ledger/🟦️.ts",
  "rule": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/🟦️.ts"
};
const workspace = process.cwd();
const load = (name: keyof typeof modules) => import(resolve(workspace, modules[name]));
const [layout, floorPort, sparse, reserve, host, rule] = await Promise.all((Object.keys(modules) as (keyof typeof modules)[]).map(load));
const placement = layout.repositoryFundedDarwinCompilerPlacementV1(workspace);
const { fence, child, root } = placement;
const quote = layout.repositorySizedDarwinCompilerChildGeometryV1(workspace);
const floor = floorPort.sampleRepositoryHostFloorV1(fence);
if (!quote || !floor) throw new Error("Missing compiler placement or host floor");
const stat = statfsSync(fence);
const backing = statSync(join(child.directory, "fixed.dmg"), { throwIfNoEntry: false });
const floorBytes = Math.max(floor.floorBytes, reserve.nativeImageCommitmentReserveBytesV1(floor.volumeBytes));
const neededBytes = Math.max(sparse.nativeImageSparseInitialBytesV1(quote.filesystemBytes), host.hostCommitmentNeededBytesV1(host.hostCommitmentChargeBytesV1(quote.maximumPhysicalBytes)));
const room = { freeBytes: stat.bavail * stat.bsize, reclaimedBytes: (backing?.blocks ?? 0) * 512, neededBytes, floorBytes, creationBytes: sparse.nativeImageSparseAdmissionBytesV1(quote.maximumPhysicalBytes) };
const contents = readdirSync(root).map(name => ({ name, kind: rule.compilerChildContentKindV1(name) }));
console.log(JSON.stringify({ pinnedBytes: child.filesystemBytes, quotedBytes: quote.filesystemBytes, contents, room, hostFits: rule.compilerChildRebirthRoomV1(room) }, null, 2));
