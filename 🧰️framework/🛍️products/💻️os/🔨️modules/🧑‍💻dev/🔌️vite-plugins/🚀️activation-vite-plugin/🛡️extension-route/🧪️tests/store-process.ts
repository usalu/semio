import { createExtensionStore } from "../../../../../🔌️plugin/🏪️store/📥️installation/🟦️.ts";
const [root, id] = process.argv.slice(2);
if (!root || !id) throw new Error("Missing store process argument");
const store = createExtensionStore({ installRoot: root, repoRoot: root, materializer: async () => { throw new Error("Unexpected materialization"); } });
await store.uninstall(id);
