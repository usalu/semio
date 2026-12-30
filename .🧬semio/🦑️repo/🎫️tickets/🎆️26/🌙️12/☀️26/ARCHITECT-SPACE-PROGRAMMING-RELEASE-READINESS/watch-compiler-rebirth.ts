import { spawn } from "node:child_process";
import { setTimeout as pause } from "node:timers/promises";
import { repositoryCommittedDarwinCompilerLaneV1, repositoryFundedDarwinCompilerPlacementV1, repositorySizedDarwinCompilerChildGeometryV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts";
import { compilerLeftoverHoldersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/../🫳️holders.ts";
import { requireNoLaneRestartHoldsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🛡️retirement/🟦️.ts";
import { unitCacheRootV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";

const workspace = process.cwd();
const end = Date.now() + 55 * 60_000;
let last = "";
while (Date.now() < end) {
 const placement = repositoryFundedDarwinCompilerPlacementV1(workspace);
 const geometry = repositorySizedDarwinCompilerChildGeometryV1(workspace);
 if (geometry && placement.child.filesystemBytes >= geometry.filesystemBytes && repositoryCommittedDarwinCompilerLaneV1(placement)) {
  console.log("The funded compiler child already meets the current quote.");
  process.exit(0);
 }
 const holders = compilerLeftoverHoldersV1(placement.child.leaseDirectory, placement.child.directory);
 let wait = holders.length ? "waiting for all active compiler image consumers" : "";
 if (!wait) {
  try { requireNoLaneRestartHoldsV1(unitCacheRootV1(placement.root)); }
  catch (error) {
   if (!(error instanceof Error) || !error.message.startsWith("Compiler lane has an active restart hold: ")) throw error;
   wait = error.message;
  }
 }
 if (!wait) {
  const exit = await new Promise<number>((resolve, reject) => {
   const setup = spawn("repo", ["tools", "setup", "all", "server"], {
    cwd: workspace, stdio: "inherit", env: { ...process.env, SEMIO_COMPILER_CHILD_REBIRTH: "opportunistic" },
   });
   setup.once("error", reject);
   setup.once("exit", code => resolve(code ?? 1));
  });
  const result = repositoryFundedDarwinCompilerPlacementV1(workspace);
  if (geometry && result.child.filesystemBytes >= geometry.filesystemBytes && repositoryCommittedDarwinCompilerLaneV1(result)) {
   console.log("Verified funded compiler filesystem growth", result.child.filesystemBytes);
   process.exit(0);
  }
  if (exit !== 0) throw Error(`The managed compiler setup exited with status ${exit}`);
  wait = "setup returned while the compiler child is still below the quoted size";
 }
 if (wait !== last) { last = wait; console.log(wait); }
 await pause(30_000);
}
throw Error("Compiler recovery watch reached its time limit");
