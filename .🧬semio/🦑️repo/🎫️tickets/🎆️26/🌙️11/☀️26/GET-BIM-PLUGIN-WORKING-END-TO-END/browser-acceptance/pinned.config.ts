/** 📌️ The Vitest config of plan B's copy with every import that leads into the live tree read from the copy, so tests run while the live tree is between two states. `PINNED_CONFIG` names the config, `PINNED_ROOT` the copy. */
import { pathToFileURL } from "node:url";
import { snapshotPin } from "../media-route-1222/pin-snapshot.mjs";
const loaded = (await import(pathToFileURL(process.env.PINNED_CONFIG!).href)).default;
const config = await (typeof loaded === "function" ? loaded({ command: "serve", mode: "test" }) : loaded);
export default { ...config, plugins: [snapshotPin(process.env.PINNED_ROOT!), ...(config.plugins ?? [])] };
