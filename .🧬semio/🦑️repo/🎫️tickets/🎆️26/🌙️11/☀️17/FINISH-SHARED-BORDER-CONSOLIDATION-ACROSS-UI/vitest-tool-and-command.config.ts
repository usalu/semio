import config from "./vitest-input-consistency.config";

export default {
  ...config,
  test: { ...config.test, include: ["**/🏗️dock-assembly/🧪️tests/tool*.test.ts", "**/🏗️dock-assembly/🧪️tests/🔗️refs.test.ts", "**/🧪️tests/🏭️registry-utilities/🟦️.ts", "**/🎯️dispatch-target-and-view-state/🧪️tests/captured-program.test.ts", "**/🎯️program-of-window/🧪️tests/🟦️.test.ts","**/🧭️input-funnel/🧪️tests/plugin-command-admission.test.ts"] },
};
