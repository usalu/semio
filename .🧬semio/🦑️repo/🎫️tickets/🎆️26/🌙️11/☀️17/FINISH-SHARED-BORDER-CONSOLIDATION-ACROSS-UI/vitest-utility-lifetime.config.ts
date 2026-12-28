import base from "./vitest-editor-targets.config";
export default {
  ...base,
  test: { ...base.test, include: ["🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎯️requested-utility/🟦️.ts"] },
};
