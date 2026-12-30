import { resolve } from "node:path";
import react from "@vitejs/plugin-react";
import { staffageBrowserCastVitePlugin } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🏗️builder/🌐️vite/🟦️.ts";
const root = resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/SHOW-MOVEMENT-ROUTES-IN-3D-PLAYGROUND");
const staffage = resolve("🎓️teaching/🏛️architecture/🧍️staffage");
export default { root, cacheDir: resolve(root, "🗑️generated/vite"), plugins: [staffageBrowserCastVitePlugin(), react()], worker: { format: "es", plugins: () => [staffageBrowserCastVitePlugin()] }, resolve: { alias: [{ find: /^@teaching\/staffage$/, replacement: resolve(staffage, "📦️packages/🟦️typescript/🟦️.ts") }, { find: /^@teaching\/staffage-react$/, replacement: resolve(staffage, "🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx") }], dedupe: ["react", "react-dom"] }, server: { fs: { allow: [resolve(".")] } } };
