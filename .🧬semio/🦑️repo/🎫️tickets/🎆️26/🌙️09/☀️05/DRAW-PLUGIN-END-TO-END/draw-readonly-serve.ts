import { join } from "node:path";
import { installHeldDrawInventory } from "./draw-held-inventory";

const root = process.cwd();
const port = Number(Bun.argv[3]);
if (!Number.isSafeInteger(port) || port < 1 || port > 65_535) throw Error("Valid loopback port required");
const inventoryReady = await installHeldDrawInventory(Bun.argv[2] ?? "");
const config = join(root, "✏️s/🧑‍💻dev/🎭️variants/🖍️draw/🏗️builder/🌐️vite/🟦️.ts");
const { createServer } = await import(join(root, "node_modules/vite/dist/node/index.js"));
const server = await createServer({ configFile: config, configLoader: "native", mode: "prototype", server: { host: "127.0.0.1", port, strictPort: true }, clearScreen: false });
if (!inventoryReady()) { await server.close(); throw Error("Held inventory was not loaded"); }
await server.listen();
server.printUrls();
console.log("Draw read-only serve PID", process.pid);
