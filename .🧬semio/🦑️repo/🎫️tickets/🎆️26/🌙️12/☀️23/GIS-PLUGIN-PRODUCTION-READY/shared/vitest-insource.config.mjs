import base from "./vitest.config.mjs";

/** 🧫️ The minimal config of `vitest.sh` under Node with in-source registration for the play tile modules and the demonstrator wrapper (its `📜️script.ts` host cannot load here). */
export default { ...base, define: {}, test: { environment: "node", include: ["**/tiles-demonstrator.test.ts"], includeSource: ["🏢️semio-tech/🎡️play/🔨️modules/📦️site/🗺️tile-serve-mode/🟦️.ts"], exclude: ["**/node_modules/**", ".cache/**"] } };
