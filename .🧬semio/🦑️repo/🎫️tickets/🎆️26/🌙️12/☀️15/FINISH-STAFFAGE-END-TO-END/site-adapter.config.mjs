import { dirname } from "node:path";
import { fileURLToPath } from "node:url";
export default { resolve: { alias: { "@teaching/staffage": fileURLToPath(new URL("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/📦️packages/🟦️typescript/🟦️.ts",import.meta.url)) } }, root: dirname(fileURLToPath(import.meta.url)), test: { include: ["site-adapter.test.ts"], maxWorkers: 1, fileParallelism: false, testTimeout: 120000 } };
