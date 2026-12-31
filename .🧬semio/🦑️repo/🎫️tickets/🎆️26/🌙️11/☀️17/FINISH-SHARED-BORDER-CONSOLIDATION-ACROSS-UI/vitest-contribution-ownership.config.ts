import config from "./vitest-shell-window-ownership.config";

export default {
  ...config,
  test: { ...config.test, include: ["**/🧪️tests/🧩️contributions-push/🟦️.ts", "**/🧪️tests/🩺️window-fault/🟦️.ts"] },
};
