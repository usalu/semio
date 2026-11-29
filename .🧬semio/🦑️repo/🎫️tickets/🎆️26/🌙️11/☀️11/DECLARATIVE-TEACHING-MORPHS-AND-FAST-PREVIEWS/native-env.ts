import { provisionNative } from "../../../../../../../🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python/🧱️native/🟦️.ts";
const native = await provisionNative({ onProgress: ({ step, fraction }) => { if (fraction === undefined || fraction === 1) console.error(`[native] ${step}`); } });
for (const [key, value] of Object.entries(native?.environment ?? {})) console.log(`export ${key}=${JSON.stringify(value)}`);
