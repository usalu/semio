import { createInterface } from "node:readline";
import { Readable } from "node:stream";

const root = process.argv[3] ?? "🧰️framework/🛍️products/🦑️repo";
const selection = process.argv[2] ?? "scriptInvocationServiceCapacityV1|serviceCapacity:|ScriptServiceCapacityV1";
const rg = Bun.spawn(["rg", "--no-heading", "-n", "--max-count", "3", "--glob", process.argv[4] ?? "*.ts", selection, root], { stdout: "pipe", stderr: "pipe" });
let written = 0;
const limit = setTimeout(() => rg.kill(), 6000);
try {
  for await (const line of createInterface({ input: Readable.fromWeb(rg.stdout as never) })) {
    if (written++ < 35) console.log(line.slice(0, 1050));
  }
  const result = await rg.exited;
  if (result > 1) console.error((await new Response(rg.stderr).text()).slice(0, 500));
  process.exitCode = result > 1 ? result : 0;
} finally {
  clearTimeout(limit);
}
