import { defineConfig } from "vitest/config";
export default defineConfig({
  root: "/Users/ueli/Documents/semio",
  test: { environment: "node", includeSource: ["**/🟦️.ts","**/🟦️.tsx","**/*.test.ts"], include: ["**/🟦️.ts","**/🟦️.tsx","**/*.test.ts"], testTimeout: 120000 },
});
