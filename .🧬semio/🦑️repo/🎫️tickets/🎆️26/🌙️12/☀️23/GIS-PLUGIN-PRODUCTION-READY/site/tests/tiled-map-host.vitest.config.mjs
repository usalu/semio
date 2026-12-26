/** 🗺️ Registers the renderer’s named tiled map test suites. */
export default {
  esbuild: { jsx: "automatic" },
  test: {
    include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/*/🟦️.{ts,tsx}"],
    environment: "jsdom",
    maxWorkers: 1,
  },
};
