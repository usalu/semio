import base from "./draw-effect-custody-vitest-dec30.mjs";
export default {
  ...base,
  resolve: { alias: [{ find: /^bun:test$/, replacement: "vitest" }] },
  test: { environment: "node", include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🏁️operation-fault-settle/actor-watchdog.test.ts"] },
};
