import { plugin } from "bun";

plugin({
  name: "Run the unchanged boot assertions under Bun",
  setup(build) {
    build.onResolve({ filter: /^vitest$/ }, () => ({
      path: "assertions",
      namespace: "boot-test",
    }));
    build.onLoad({ filter: /.*/, namespace: "boot-test" }, () => ({
      loader: "js",
      contents: 'export { describe, expect, it } from "bun:test";',
    }));
  },
});
