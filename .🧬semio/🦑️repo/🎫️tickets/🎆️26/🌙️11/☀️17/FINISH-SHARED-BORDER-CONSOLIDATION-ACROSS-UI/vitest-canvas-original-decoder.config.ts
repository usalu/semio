import config from "./vitest-staged-window.config";

export default {
  ...config,
  test: { ...config.test, include: [
    "**/🖼️canvas-original-decode/🧪️tests/🟦️.ts",
    "**/📦️original-port/🧪️tests/🟦️.ts",
  ] },
};
