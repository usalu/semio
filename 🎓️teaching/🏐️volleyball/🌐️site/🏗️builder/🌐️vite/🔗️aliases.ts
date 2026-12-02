import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const siteRoot = resolve(fileURLToPath(new URL("../..", import.meta.url)));
export const bundleRoot = resolve(siteRoot, "📦️packages/🟦️typescript");
export const repoRoot = resolve(siteRoot, "../../..");
const teaching = resolve(repoRoot, "🎓️teaching");
const uiReact = resolve(repoRoot, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react");

/** 🧭️ Shared source resolution for the production builder and the test runner. */
export const volleyballAliases = [
  { find: /^@teaching\/volleyball$/, replacement: resolve(teaching, "🏐️volleyball/📦️packages/🟦️typescript/🟦️.ts") },
  { find: /^@teaching\/staffage$/, replacement: resolve(teaching, "🏛️architecture/🧍️staffage/📦️packages/🟦️typescript/🟦️.ts") },
  { find: /^@semio-tech\/ui-react\/introduction$/, replacement: resolve(uiReact, "👋️introduction/🟦️.tsx") },
  { find: /^@semio-tech\/ui-react$/, replacement: resolve(uiReact, "📦️packages/🟦️typescript/🟦️.tsx") },
  { find: /^@semio-tech\/ui-react\/i18n$/, replacement: resolve(uiReact, "📦️packages/🟦️typescript/🌐️i18n/🟦️.ts") },
  { find: /^@semio-tech\/ui-react\/chrome$/, replacement: resolve(uiReact, "🪟️chrome/🟦️.ts") },
  { find: /^@semio-tech\/framework$/, replacement: resolve(repoRoot, "🧰️framework/📦️packages/🟦️typescript/🟦️.ts") },
];
