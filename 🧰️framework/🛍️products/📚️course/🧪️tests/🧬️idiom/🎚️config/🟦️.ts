// #region 🔌️Adapters
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
// #endregion 🔌️Adapters

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../📦️packages/🟦️typescript");

/** 🧬️ Vitest for the Semio idiom acceptance test, in node with no source of the course loaded: the static lint (CSS and TSX read as text) always, the browser geometry test against the shared dev page only with `IDIOM_BROWSER=1` (`IDIOM_BASE`, `IDIOM_VIEWPORTS`, `IDIOM_SCHEMES`, `IDIOM_SCREENS` narrow it). */
export default {
  root,
  test: {
    root,
    name: "@semio-tech/course-idiom",
    mode: "test",
    environment: "node",
    testTimeout: 60_000,
    include: ["../../🧪️tests/🧬️idiom/🟦️.test.ts", ...(process.env.IDIOM_BROWSER ? ["../../🧪️tests/🧬️idiom/🧪️probes.test.ts", "../../🧪️tests/🧬️idiom/🌐️browser.test.ts"] : [])],
    passWithNoTests: false,
  },
};
