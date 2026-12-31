import { statfsSync } from "node:fs";
import { dirname } from "node:path";

const [manifest, ...cargoArguments] = process.argv.slice(2);
if (!manifest || !cargoArguments.length) throw Error("Provide the workspace manifest and Cargo command.");

const minimumBytes = 8n * 1024n ** 3n;
const workspace = dirname(manifest);
let announced = 0;
const availableBytes = () => {
  const capacity = statfsSync(workspace, { bigint: true });
  return capacity.bavail * capacity.bsize;
};
for (;;) {
  const free = availableBytes();
  if (free >= minimumBytes) {
    console.log(`Starting the managed Cargo retry with ${free} bytes free.`);
    const status = await Bun.spawn([
      "repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1",
      "--", ...cargoArguments, "--manifest-path", manifest,
    ], { stdin: "ignore", stdout: "inherit", stderr: "inherit" }).exited;
    if (status !== 75 || availableBytes() >= minimumBytes) process.exit(status);
    console.log("The host lost disk capacity during Cargo preparation. Retrying after the floor recovers.");
    announced = Date.now();
  }
  if (Date.now() - announced >= 120_000) {
    console.log(`Waiting for Cargo's 8 GiB admission floor. Currently ${free} bytes free.`);
    announced = Date.now();
  }
  await Bun.sleep(20_000);
}
