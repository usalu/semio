import siteTests, { viewportTestFile } from "../🟦️.ts";

/** 🎭️ Vitest runs the viewport journeys against a verified release or an explicitly supplied URL. */
export default {
  ...siteTests,
  test: { ...siteTests.test, name: "@teaching/volleyball-site-browser", include: [viewportTestFile], exclude: [] },
};
