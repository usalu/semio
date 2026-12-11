/** 🧪️ Runs the authored Canvas2dHost input contract without the workspace build plugins. */
export default {
  test: {
    environment: "jsdom",
    include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🖱️input-contract/🟦️.tsx"],
    maxWorkers: 1,
    fileParallelism: false,
  },
};
