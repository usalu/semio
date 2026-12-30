import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const testing = createRequire(require.resolve("@testing-library/react"));
export default {
  resolve: { alias: [{ find: /^react-dom$/, replacement: testing.resolve("react-dom") }, { find: /^react-dom\/client$/, replacement: testing.resolve("react-dom/client") }, { find: /^react$/, replacement: testing.resolve("react") }] },
  esbuild: { jsx: "automatic" },
  test: { environment: "jsdom", include: ["🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🧪️tests/🧲️playground-drag/🟦️.tsx"] }
};
