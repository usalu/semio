/** 📊️ Records release chunk ownership without changing the shipped files. */
import { writeFileSync } from "node:fs";
import { defineConfig, type Plugin } from "vite";
import release from "../../☀️26/STAFFAGE-PRODUCTION-RELEASE/resume-release.ts";

const attribution: Plugin = {
  name: "staffage-release-attribution",
  generateBundle: {
    order: "post",
    handler(_options, bundle) {
      const output = process.env.STAFFAGE_ATTRIBUTION_FILE;
      if (!output) return;
      const chunks = Object.values(bundle).flatMap((chunk) => chunk.type === "asset" ? [] : [{
        file: chunk.fileName,
        entry: chunk.isEntry,
        facade: chunk.facadeModuleId,
        imports: chunk.imports,
        dynamicImports: chunk.dynamicImports,
        bytes: Buffer.byteLength(chunk.code),
        modules: Object.entries(chunk.modules).map(([id, module]) => ({ id, rendered: module.renderedLength })).sort((a, b) => b.rendered - a.rendered),
      }]);
      writeFileSync(output, JSON.stringify(chunks));
    },
  },
};

export default defineConfig((environment) => {
  const config = release(environment);
  return { ...config, plugins: [...(config.plugins ?? []), attribution] };
});
