/** 🧾️ Admit the complete editing suite before starting either tool. */
import { join } from "node:path";

export async function planEditingTests(root: string, repoRoot: string, check: (path: string) => Promise<void>): Promise<string[][]> {
  const source = join(root, "🟦️.ts");
  const tests = join(root, "🧪️tests/🟦️.ts");
  const ownership = join(root, "🧪️tests/🧭️ownership/🟦️.ts");
  await Promise.all([source, tests, ownership].map(path => check(path)));
  return [
    [join(repoRoot,"node_modules/typescript/bin/tsc"),"--noEmit","--strict","--noUncheckedIndexedAccess","--skipLibCheck","--target","ES2022","--module","ESNext","--moduleResolution","bundler","--allowImportingTsExtensions",source],
    ["test", tests, ownership],
  ];
}
