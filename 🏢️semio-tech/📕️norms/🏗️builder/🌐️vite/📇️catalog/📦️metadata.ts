import { writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import type { normsBuildStampV1 } from "./🟦️.ts";
import { NORMS_COPIED_NPM_PACKAGES, normsNpmNotices, requireNormsNpmNoticesV1 } from "../../../🔨️modules/⚖️licences/🟦️.ts";
import { NORMS_BROWSER_RELEASE_META, NORMS_NPM_NOTICES_FILE, NORMS_RELEASE_STAMP_FILE } from "../../../🔨️modules/📦️assembly/🔏️stamp/🟦️.ts";

/** 🧾️ Collects main and worker inputs and emits the managed bundle's private release metadata. */
export function normsBundleMetadataV1(root: string, file: string | undefined, stamp: ReturnType<typeof normsBuildStampV1>) {
  const seen = new Set<string>();
  const plugin = (worker: boolean) => ({
    name: worker ? "semio-norms-worker-modules" : "semio-norms-bundled-modules",
    generateBundle(this: { emitFile(value: { type: "asset"; fileName: string; source: string }): void }, _options: unknown, output: Record<string, { type: string; moduleIds?: readonly string[]; originalFileNames?: readonly string[] }>) {
      for (const item of Object.values(output)) for (const id of item.type === "chunk" ? item.moduleIds! : (item.originalFileNames ?? [])) seen.add(item.type === "chunk" ? id : resolve(root, id));
      const roster = JSON.stringify([...seen].sort()) + "\n";
      if (file) writeFileSync(file, roster);
      if (stamp && !worker) {
        const workspace = resolve(root, "../.."), copied = NORMS_COPIED_NPM_PACKAGES.map(name => join(workspace, "node_modules", name));
        const notices = normsNpmNotices([...seen].sort(), copied, "@semio-tech/", { strict: true });
        const payload = { version: 1, notices };
        requireNormsNpmNoticesV1(payload);
        this.emitFile({ type: "asset", fileName: NORMS_NPM_NOTICES_FILE, source: JSON.stringify(payload) + "\n" });
      }
    },
  });
  const identity = stamp && {
    name: "semio-norms-release-identity",
    transformIndexHtml: () => [{ tag: "meta", attrs: { name: NORMS_BROWSER_RELEASE_META, content: stamp.browserOutputsDigest } }],
    generateBundle(this: { emitFile(value: { type: "asset"; fileName: string; source: string }): void }) {
      this.emitFile({ type: "asset", fileName: NORMS_RELEASE_STAMP_FILE, source: JSON.stringify(stamp) + "\n" });
    },
  };
  return { main: plugin(false), worker: () => plugin(true), identity };
}
