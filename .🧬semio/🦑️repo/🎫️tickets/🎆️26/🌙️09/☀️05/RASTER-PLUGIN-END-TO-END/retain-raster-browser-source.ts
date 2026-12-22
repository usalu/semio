import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const [root, digest] = process.argv.slice(2);
if (!root || !/^[a-f0-9]{64}$/.test(digest ?? "")) throw new Error("Expected an exact checkout root and digest");

const hold = new AbortController();
await withExistingCheckoutSnapshotV1(process.cwd(), root, hold.signal, async snapshot => {
  if (snapshot.root !== root || snapshot.digest !== digest) throw new Error("Held source identity differs");
  console.log("Held corrected Raster source", snapshot.digest, process.pid);
  await new Promise<void>(resolve => {
    const timer = setTimeout(finish, 14_400_000);
    function finish() {
      clearTimeout(timer);
      process.off("SIGTERM", finish);
      process.off("SIGINT", finish);
      resolve();
    }
    process.on("SIGTERM", finish);
    process.on("SIGINT", finish);
  });
});
