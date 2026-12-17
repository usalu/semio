/** 🧵️ Checks that parent-only Node flags do not prevent findings workers from starting. */
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";

const fixture = resolve(import.meta.dirname, "../../../🧫️fixtures/👤️sample-figure/🔣️.json");
const schema = resolve(import.meta.dirname, "../../../🧬️schema/🔣️.json");
const findings = pathToFileURL(resolve(import.meta.dirname, "../../../🎯️targets/⚛️react/🌐️vite/🩺️findings/🟦️.ts")).href;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "node-heap-limit": {
      subject: () => {
        const script = `import { readFileSync } from "node:fs"; import { StaffageFindings } from ${JSON.stringify(findings)}; const service = new StaffageFindings({threads: 1}); try { const issues = await service.ask("fixture", readFileSync(${JSON.stringify(fixture)}, "utf8")).findings; console.log(JSON.stringify({valid: issues.length === 0})); } finally { await service.close(); }`;
        return { projection: JSON.parse(execFileSync(process.execPath, ["--max-old-space-size=2304", "--experimental-transform-types", "--disable-warning=ExperimentalWarning", "--input-type=module", "-e", script], { encoding: "utf8" })) };
      },
      oracle: () => ({ projection: { valid: !!new Ajv({ strict: false }).compile(JSON.parse(readFileSync(schema, "utf8")))(JSON.parse(readFileSync(fixture, "utf8"))) } }),
    },
  },
});
