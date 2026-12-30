import { statSync, statfsSync } from "node:fs";
import { join } from "node:path";
import { repositorySizedDarwinCompilerChildGeometryV1, repositoryFundedDarwinCompilerPlacementV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts";
import { compilerChildRebirthRoomV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/🟦️.ts";
import { sampleRepositoryHostFloorV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🛡️floor/🟦️.ts";
import { nativeImageSparseAdmissionBytesV1, nativeImageSparseInitialBytesV1 } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts";
import { nativeImageCommitmentReserveBytesV1 } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🟦️.ts";
import { hostCommitmentChargeBytesV1, hostCommitmentNeededBytesV1 } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🌍️host-ledger/🟦️.ts";

const workspace = process.cwd();
const quoted = repositorySizedDarwinCompilerChildGeometryV1(workspace);
const { child, fence } = repositoryFundedDarwinCompilerPlacementV1(workspace);
const floor = sampleRepositoryHostFloorV1(fence);
if (!quoted || !floor) throw Error("Compiler geometry and current host floor required");
const stats = statfsSync(fence);
const measured = {
  freeBytes: stats.bavail * stats.bsize,
  reclaimedBytes: (statSync(join(child.directory, "fixed.dmg"), { throwIfNoEntry: false })?.blocks ?? 0) * 512,
  neededBytes: Math.max(nativeImageSparseInitialBytesV1(quoted.filesystemBytes), hostCommitmentNeededBytesV1(hostCommitmentChargeBytesV1(quoted.maximumPhysicalBytes))),
  floorBytes: Math.max(floor.floorBytes, nativeImageCommitmentReserveBytesV1(floor.volumeBytes)),
  creationBytes: nativeImageSparseAdmissionBytesV1(quoted.maximumPhysicalBytes),
};
console.log(JSON.stringify({ pinned: child.filesystemBytes, quoted: quoted.filesystemBytes, ...measured, fits: compilerChildRebirthRoomV1(measured) }));
