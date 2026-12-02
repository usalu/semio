import { test, expect } from "bun:test";
import { resolve } from "node:path";
import { createHash } from "node:crypto";
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs";

const root = process.cwd();
const moduleAt = (path: string) => import(resolve(root, path));
await moduleAt("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🪪️native-birth/🟦️.ts");
const { declareBuildTestEnvelopeV1, withBuildTestInvocationV1 } = await moduleAt("🧰️framework/🔨️modules/🏃️process/🧪️testing/📥️invocation/🟦️.ts");
const { withCourseAssignmentPdfsV1 } = await moduleAt("🎓️teaching/🏛️architecture/📚️course/🏗️builder/🌐️vite/📦️assignments/🟦️.ts");
const { readCourseAssignmentPdfsV1 } = await moduleAt("🎓️teaching/🏛️architecture/📚️course/🏗️builder/🌐️vite/📖️assignments/🟦️.ts");
const { viteRuntimeEnvironmentV1 } = await moduleAt("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/📥️environment/🏃️runtime/🟦️.ts");

declareBuildTestEnvelopeV1({ owner: "test:course-pdf-transport", maximumElapsedMilliseconds: 120000, capabilities: { grant: { kind: "native-build-caller", arguments: ["run", "@teaching/architecture-course:test-e2e"], scratch: "sandbox" } } });

test("published course PDFs pass the real retained transport and independent PDF parser", () => withBuildTestInvocationV1(async (invocation: any) => {
  await withCourseAssignmentPdfsV1(root, invocation, async (channels: any[]) => {
    expect(channels).toHaveLength(1);
    const channel = channels[0], headers = { authorization: "Bearer " + channel.secret };
    expect((await fetch(channel.endpoint + "/missing.pdf")).status).toBe(403);
    expect((await fetch(channel.endpoint + "/missing.pdf", { headers })).status).toBe(404);
    const files: Map<string, Uint8Array> = await readCourseAssignmentPdfsV1(viteRuntimeEnvironmentV1(channels));
    expect(files.size).toBe(6);
    for (const [name, bytes] of files) {
      const response = await fetch(channel.endpoint + "/" + name, { headers });
      expect(response.status).toBe(200);
      expect(response.headers.get("content-type")).toBe("application/pdf");
      expect(Number(response.headers.get("content-length"))).toBe(bytes.length);
      expect(createHash("sha256").update(new Uint8Array(await response.arrayBuffer())).digest("hex")).toBe(createHash("sha256").update(bytes).digest("hex"));
      const pdf = await getDocument({ data: bytes.slice(), useSystemFonts: true }).promise;
      expect(pdf.numPages).toBeGreaterThan(0);
      const page = await pdf.getPage(1), content = await page.getTextContent();
      expect(content.items.length).toBeGreaterThan(0);
      await pdf.destroy();
    }
  });
}), 120000);
