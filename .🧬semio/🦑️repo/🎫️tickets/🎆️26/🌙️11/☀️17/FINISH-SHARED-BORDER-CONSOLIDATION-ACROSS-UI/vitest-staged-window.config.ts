import config from "./vitest-tool-and-command.config";

export default {
  ...config,
  test: { ...config.test, include: [...config.test.include, "**/📝️staging/{execution,lifecycle,session}.test.ts"] },
};
