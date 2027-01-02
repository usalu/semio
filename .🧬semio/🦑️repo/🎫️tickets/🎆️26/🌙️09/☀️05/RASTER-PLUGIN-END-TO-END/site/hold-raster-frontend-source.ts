/** 🧷️ Keeps exact managed Raster source cuts available while the release waits for capacity. */
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
const args = process.argv.slice(2);
if (!args.length || args.length % 2 !== 0) throw Error("Exact Raster source root and digest pairs required");
for (let index = 0; index < args.length; index += 2) {
    if (!args[index] || !/^[a-f0-9]{64}$/u.test(args[index + 1]!)) throw Error("Exact Raster source required");
}
const controller = new AbortController();
const cancel = () => controller.abort();
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
async function hold(index: number): Promise<void> {
    if (index >= args.length) {
        console.log("All requested Raster sources are held");
        const idle = setInterval(() => {}, 60_000);
        try {
            await new Promise<void>(resolve => {
                if (controller.signal.aborted) resolve();
                else controller.signal.addEventListener("abort", () => resolve(), { once: true });
            });
        } finally {
            clearInterval(idle);
        }
        return;
    }
    await withExistingCheckoutSnapshotV1(process.cwd(), args[index]!, controller.signal, async snapshot => {
        if (snapshot.digest !== args[index + 1]) throw Error("Managed source differs from the verified Raster cut");
        console.log("Retained Raster source " + snapshot.digest);
        await hold(index + 2);
    });
}
await hold(0);
