import { resolve } from "node:path";
import { createReleasePreviewServer } from "./📦️release-preview-server.mjs";

const [checkout, portValue = "6083"] = process.argv.slice(2);
const port = Number(portValue);
if (!checkout || process.argv.length > 4 || !Number.isInteger(port) || port < 1 || port > 65535) {
  throw new Error("usage: serve-pages-checkout.mjs <checkout> [port]");
}

const server = createReleasePreviewServer(resolve(checkout), { managedOnly: true });
server.listen(port, "127.0.0.1", () => console.log(`Pages checkout is ready at http://127.0.0.1:${port}/`));
