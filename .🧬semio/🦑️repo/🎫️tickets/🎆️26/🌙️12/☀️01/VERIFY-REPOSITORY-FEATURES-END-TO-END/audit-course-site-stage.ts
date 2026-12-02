import { createHash } from "node:crypto";
import { mkdtempSync, readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { gzipSync } from "node:zlib";
import inputs from "./course-pdf-digests.json" with { type: "json" };

const generated = join(import.meta.dirname, "🗑️generated");
const source = join(generated, "course-static-real-pdfs", "site");
const { releaseProctorOrigin, siteArtifactProblems, stageCourseSiteArtifact } = await import(
  resolve("🎓️teaching/🏛️architecture/📚️course/🚀️deploy/🌐️site/🟦️.ts")
);
const origin = releaseProctorOrigin();
const refused = siteArtifactProblems(source, origin);
if (refused.length) throw Error(refused.join("\n"));
const html = readFileSync(join(source, "index.html"), "utf8");
const entry = html.match(/<script\b[^>]*\btype="module"[^>]*\bsrc="\/([^"]+)"/u)?.[1];
if (!entry) throw Error("The release document is missing its entry module");
const entryBytes = readFileSync(join(source, decodeURIComponent(entry)));
const posterKey = "PhysicalFundamentals_FullSection.png";
if (entryBytes.includes(posterKey)) throw Error("Clip poster metadata leaked into the initial entry");
const assets = join(source, "assets");
if (!readdirSync(assets).some((file) => file.endsWith(".js") && readFileSync(join(assets, file)).includes(posterKey))) throw Error("Clip poster metadata is missing from the built site");
console.log("Initial entry gzip:", gzipSync(entryBytes).length, "bytes");
const staged = join(mkdtempSync(join(generated, "course-static-stage-")), "pages");
stageCourseSiteArtifact(source, staged, origin);

for (const [file, [, digest]] of Object.entries(inputs)) {
  const actual = createHash("sha256").update(readFileSync(join(staged, "assignments", file))).digest("hex");
  if (actual !== digest) throw Error("Staged assignment digest mismatch for " + file);
}
const headers = readFileSync(join(staged, "_headers"), "utf8");
if (!headers.includes("frame-ancestors 'self'")) throw Error("Site response headers did not allow same-origin frames");
console.log("Validated and staged the release-mode site, six byte-identical PDFs, and same-origin framing headers");
