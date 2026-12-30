import { resolve } from "node:path";
import { chromium } from "playwright";
import { browserArgs } from "../🔬️raster-check-driver.ts";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { verifyRasterLargeArchive } from "./raster-large-archive-gate.ts";

const folder = process.argv[2];
if (!folder) throw new Error("Packed site folder required");
const { server, origin } = await serveStaticSite(resolve(folder));
try {
  const browser = await chromium.launch({ headless: true, args: browserArgs });
  try { await verifyRasterLargeArchive(browser, origin); }
  finally { await browser.close(); }
} finally { server.closeAllConnections(); server.close(); }
