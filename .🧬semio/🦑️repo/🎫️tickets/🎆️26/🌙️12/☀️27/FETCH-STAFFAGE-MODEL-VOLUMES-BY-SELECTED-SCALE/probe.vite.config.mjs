import { resolve } from "node:path";
import react from "@vitejs/plugin-react";
import { staffageAssetVitePlugin } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🟦️.ts";
import { staffageBrowserCastVitePlugin } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🏗️builder/🌐️vite/🟦️.ts";
const root = resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FETCH-STAFFAGE-MODEL-VOLUMES-BY-SELECTED-SCALE");
const staffage = resolve("🎓️teaching/🏛️architecture/🧍️staffage");
export default { root, cacheDir: resolve(root, "🗑️generated/vite"), plugins: [staffageBrowserCastVitePlugin(), staffageAssetVitePlugin(), react()], resolve: { alias: [{ find: /^@teaching\/staffage$/, replacement: resolve(staffage, "📦️packages/🟦️typescript/🟦️.ts") }] }, server: { fs: { allow: [resolve(".")] }, watch: null, hmr: false } };
