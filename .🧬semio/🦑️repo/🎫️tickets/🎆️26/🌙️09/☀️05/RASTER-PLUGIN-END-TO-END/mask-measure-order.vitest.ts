import { defineConfig } from "vitest/config";

export default defineConfig({ test: { environment: "jsdom", include: ["**/mask-measure-order.test.tsx", "**/mask-measure-shell.test.tsx", "**/mask-measure-brush-cancel.test.tsx", "**/🧪️tests/🖱️selection-focus/🟦️.tsx", "**/mask-measure-owner.test.ts", "**/🧪️tests/🎚️window-measure-controls/🟦️.tsx", "**/🧪️tests/📝️explicit-draft/🟦️.ts"], fileParallelism: false } });
