/** 🧪️ The exported folder is complete, answers like a static host and is refused when it refers to another host. */
import {expect, test} from "bun:test";
import {existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname, join} from "node:path";
import {get} from "node:http";
import {exportStaticSite, serveStaticSite, staticSiteChannelFindings, staticSiteDescriptorFindings, staticSiteFindings} from "../🟦️.ts";
import law from "./🧫️fixtures/🔣️.json";

const write = (root: string, name: string, text: string): void => {mkdirSync(dirname(join(root, name)), {recursive: true}); writeFileSync(join(root, name), text);};

/** 📥️ Bytes that arrive before an answer ends or breaks, without the retries of fetch. */
const received = (url: string): Promise<number> => new Promise(done => get(url, {agent: false}, response => {
  let bytes = 0;
  response.on("data", chunk => bytes += chunk.length).on("error", () => done(bytes)).on("close", () => done(bytes));
}).on("error", () => done(0)));

test("export and serve", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-")), distribution = join(root, "dist"), site = join(root, "site");
  try {
    for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
    await exportStaticSite(distribution, site, "energy", [], undefined, []);
    expect(staticSiteFindings(site)).toEqual([]);
    const {server, url} = await serveStaticSite(site);
    try {
      for (const row of law.requests) {
        const response = await fetch(url + row.path);
        expect([row.path, response.status, response.headers.get("content-type")]).toEqual([row.path, row.status, row.type]);
        expect(response.headers.get("cross-origin-embedder-policy")).toBeNull();
      }
      const page = await (await fetch(url)).text();
      expect(page).toContain(law.title);
      expect(page).toContain("/storage-worker.js");
      write(distribution, "🧶️bundles/app.js", "export const a = 2;\n");
      const next = join(root, "next");
      await exportStaticSite(distribution, next, "energy", [], site, []);
      const trees = (folder: string): string[] => JSON.parse(readFileSync(join(folder, "release.json"), "utf8")).trees;
      for (const tree of trees(site)) expect(existsSync(join(next, tree.slice(1, -1)))).toBe(true);
      expect(trees(next)).not.toEqual(trees(site));
      await fetch(url + "__break?part=storage-worker");
      expect(await received(url + "storage-worker.js")).toBeLessThan(statSync(join(site, "storage-worker.js")).size);
      expect((await fetch(url + "storage-worker.js")).status).toBe(200);
    } finally {server.close();}
    write(site, law.foreign.file, law.foreign.text);
    expect(staticSiteFindings(site).length).toBeGreaterThan(0);
    await expect(exportStaticSite(distribution, site, "energy", [], undefined, [])).rejects.toThrow("not empty");
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("an interface and a component of different app channel versions are refused", () => {
  for (const row of law.channel.cases) {
    const root = mkdtempSync(join(tmpdir(), "static-site-channel-"));
    try {
      write(join(root, "source"), "🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts", law.channel.constant);
      mkdirSync(join(root, "bundle"));
      for (const [name, value] of Object.entries(row.descriptors)) write(join(root, "bundle"), name, JSON.stringify(value));
      expect([row.name, staticSiteChannelFindings(join(root, "bundle"), join(root, "source")).length > 0]).toEqual([row.name, row.refused]);
    } finally {rmSync(root, {recursive: true, force: true});}
  }
});

test("a site with another descriptor than its component's, or one lacking an action, is refused", () => {
  for (const row of law.descriptor.cases) {
    const root = mkdtempSync(join(tmpdir(), "static-site-descriptor-"));
    try {
      write(join(root, "component"), "🔣️.json", row.component);
      mkdirSync(join(root, "bundle"));
      if (row.site !== null) write(join(root, "bundle"), "🔌️plugin-modules/🏬️energy/🔣️.json", row.site);
      expect([row.name, staticSiteDescriptorFindings(join(root, "bundle"), join(root, "component"), law.descriptor.required).length > 0]).toEqual([row.name, row.refused]);
    } finally {rmSync(root, {recursive: true, force: true});}
  }
});
