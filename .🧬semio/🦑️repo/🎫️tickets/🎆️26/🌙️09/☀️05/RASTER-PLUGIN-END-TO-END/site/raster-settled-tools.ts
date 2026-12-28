import { verifyRasterSettledTools } from "./raster-release-browser.ts";

const folder = process.argv[2];
if (!folder) throw new Error("Provide the packed Raster site to verify");
await verifyRasterSettledTools(folder);
