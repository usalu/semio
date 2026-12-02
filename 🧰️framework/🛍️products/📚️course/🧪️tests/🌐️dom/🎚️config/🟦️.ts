// #region 🔌️Adapters
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
// #endregion 🔌️Adapters

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../📦️packages/🟦️typescript");

/** 🌐️ Vitest in a DOM (jsdom) for the course's load-failure suite: the learner's notices and reload controls are rendered and read as DOM, so they run here rather than in the node config of `@semio-tech/course`. */
export default {
  root,
  test: {
    root,
    name: "@semio-tech/course-dom",
    mode: "test",
    environment: "jsdom",
    include: ["../../🧪️tests/📥️load-failures/🟦️.tsx"],
    setupFiles: [resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    passWithNoTests: false,
  },
};
