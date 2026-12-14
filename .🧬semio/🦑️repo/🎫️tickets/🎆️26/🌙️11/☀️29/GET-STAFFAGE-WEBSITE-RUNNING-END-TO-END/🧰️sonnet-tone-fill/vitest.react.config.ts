/** [DEBUG] Runs one React test file by path: CASE is the test folder name under 🧪️tests. */
import { defineConfig } from "vitest/config";
const react = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react";
export default defineConfig({ root: react, test: { environment: "jsdom", include: [`**/🧪️tests/${process.env.CASE}/🟦️.tsx`] } });
