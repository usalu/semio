import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    environment: "jsdom",
    include: ["**/🧪️tests/🫥️pending-import/🟦️.tsx", "**/🧪️tests/✋️space-pan/🟦️.tsx", "**/📥️document-load-effects/🧪️tests/🟦️.ts", "**/📐️picture-limit/🧪️tests/🟦️.ts", "**/📐️picture-limit/🧪️tests/🚚️import/🟦️.ts", "**/⚓️dock/🧪️tests/navbar-band.test.tsx", "**/🔝️Navbar/🧪️tests/geometry.test.tsx"],
  },
});
