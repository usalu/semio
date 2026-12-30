import { resolve } from "node:path";
const windowSearch = "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🧪️tests/🧩️component/🟦️.tsx";
const panelTabBar = "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧭️PanelTabBar";
export default {
  cacheDir: resolve(import.meta.dirname, "🗑️generated/window-ownership-current"),
  esbuild: { jsx: "automatic" },
  test: {
    environment: "jsdom",
    include: [resolve(windowSearch), resolve(import.meta.dirname, "🧪️nested-menu-scroll.test.tsx"),
      resolve(panelTabBar, "overflow.test.tsx"), resolve(panelTabBar, "wrap.test.tsx")],
    maxWorkers: 1,
    fileParallelism: false,
  },
};
