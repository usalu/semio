import { fileURLToPath } from "node:url";

export default {
  cacheDir: fileURLToPath(new URL("./🗑️generated/window-chrome-scope", import.meta.url)),
  test: { environment: "node", include: ["🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/scope.test.ts"], maxWorkers: 1 },
};
