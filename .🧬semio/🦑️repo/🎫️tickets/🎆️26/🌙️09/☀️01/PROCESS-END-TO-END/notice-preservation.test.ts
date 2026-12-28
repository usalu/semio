import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdtemp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { preservePagesNotice } from "./notice-preservation.ts";
import { publishStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";

const notice = "THIRD-PARTY-NOTICES.txt";
const receipt = (content: string) => ({version: 1 as const, host: "process.semio-tech.com", files: [{path: notice, bytes: Buffer.byteLength(content), sha256: createHash("sha256").update(content).digest("hex")}]});

test("the inspected candidate retains only a verified existing notice when the new distribution lacks one", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR!, "notice-"));
  const target = join(root, "target"), packed = join(root, "packed");
  try {
    await mkdir(target); await mkdir(packed);
    await writeFile(join(target, notice), "previous notice");
    await preservePagesNotice(packed, target, "process.semio-tech.com", receipt("previous notice"));
    expect(await readFile(join(packed, notice), "utf8")).toBe("previous notice");
    await rm(join(packed, notice));
    await expect(preservePagesNotice(packed, target, "process.semio-tech.com", receipt("different"))).rejects.toThrow();
    await expect(preservePagesNotice(packed, target, "process.semio-tech.com")).rejects.toThrow();
    await writeFile(join(target, ".static-site.json"), JSON.stringify(receipt("previous notice")));
    await preservePagesNotice(packed, target, "process.semio-tech.com");
    expect(await readFile(join(packed, notice), "utf8")).toBe("previous notice");
    await writeFile(join(packed, notice), "fresh notice");
    await preservePagesNotice(packed, target, "process.semio-tech.com", receipt("different"));
    expect(await readFile(join(packed, notice), "utf8")).toBe("fresh notice");
  } finally { await rm(root, {recursive: true, force: true}); }
});

test("the inspected notice is included in the atomic publication", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR!, "notice-pub-"));
  const target = join(root, "target"), packed = join(root, "packed");
  const old = "old notice", index = fixture.index;
  try {
    await mkdir(join(target, ".git"), {recursive: true}); await mkdir(packed);
    await writeFile(join(target, ".git", "HEAD"), "ref: refs/heads/main\n");
    await writeFile(join(target, "CNAME"), fixture.site.host + "\n");
    await writeFile(join(target, "index.html"), index);
    await writeFile(join(target, notice), old);
    await writeFile(join(packed, "index.html"), index);
    const baseline = {...receipt(old), host: fixture.site.host, files: [...receipt(old).files, {path: "index.html", bytes: Buffer.byteLength(index), sha256: createHash("sha256").update(index).digest("hex")}]};
    await preservePagesNotice(packed, target, fixture.site.host, baseline);
    const options = {source: packed, target, site: fixture.site, image: new Uint8Array([137,80,78,71]), baseline};
    const verifiedPreview = await publishStaticSite({...options, dryRun: true, inspectPreview: async staged => {
      expect(await readFile(join(staged, notice), "utf8")).toBe(old);
    }});
    expect(verifiedPreview.files.some(file => file.path === notice)).toBe(true);
    await publishStaticSite({ ...options, verifiedPreview: { scope: "publication", receipt: verifiedPreview } });
    expect(await readFile(join(target, notice), "utf8")).toBe(old);
  } finally { await rm(root, {recursive: true, force: true}); }
});
