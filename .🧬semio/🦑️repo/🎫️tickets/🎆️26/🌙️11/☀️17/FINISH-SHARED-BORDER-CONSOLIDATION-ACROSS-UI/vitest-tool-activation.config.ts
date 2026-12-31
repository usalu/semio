import config from "./vitest-input-consistency.config";

export default {
  ...config,
  test: { ...config.test, include: ["**/🎯️input-ledger/🧪️tests/*activation.test.ts", "**/🧪️tests/🎯️input-ledger/🟦️.ts"] },
};
