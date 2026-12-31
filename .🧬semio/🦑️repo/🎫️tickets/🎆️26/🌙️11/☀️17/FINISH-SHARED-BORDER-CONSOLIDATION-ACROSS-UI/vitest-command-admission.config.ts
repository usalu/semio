import config from "./vitest-input-consistency.config";

export default {
  ...config,
  test: { ...config.test, include: ["**/🧭️input-funnel/🧪️tests/plugin-command-admission.test.ts"] },
};
