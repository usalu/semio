import { test, expect } from "bun:test";
import Ajv from "ajv";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import fixture from "./native-root-controller-fixture.json" with {type:"json"};
import { openParentControlledPageV1 } from "./poc-native-root-controller.mjs";

const validRow = new Ajv().compile({type:"object",required:["pathname","bytes","sha256","serviceWorker","status"],additionalProperties:false,properties:{pathname:{type:"string"},bytes:{type:"integer",minimum:0},sha256:{type:"string",pattern:"^[a-f0-9]{64}$"},serviceWorker:{type:"boolean"},status:{type:"integer",minimum:200,maximum:299}}});
const expectedHash = text => createHash("sha256").update(Buffer.from(text)).digest("hex");

class FakePage {
  listeners = new Set();
  visits = [];
  evaluations = 0;
  detached = 0;
  constructor(row) { this.row = row; }
  async goto(url) {
    this.visits.push(url);
    if (this.visits.length === 2) {
      for (const file of fixture.files) {
        if (file.path === this.row.omit) continue;
        const path = file.path === "index.html" ? fixture.mount : fixture.mount + file.path;
        const bytes = Buffer.from(file.path === this.row.corrupt ? "altered" : file.text);
        const status = file.path === this.row.statusFile ? this.row.status : 200;
        const response = {url:()=>fixture.origin+path, request:()=>({resourceType:()=>file.type}), body:async()=>bytes, fromServiceWorker:()=>true, status:()=>status};
        for (const listener of this.listeners) listener(response);
      }
    }
    return {status:()=>200};
  }
  async evaluate() {
    this.evaluations++;
    if (this.evaluations === 1) return undefined;
    if (this.evaluations === 2) return this.row.initial === null ? null : new URL(this.row.initial, fixture.origin).href;
    return fixture.origin + "/sw.js";
  }
  async waitForFunction() {}
  async addInitScript() {}
  on(name,listener) { if (name === "response") this.listeners.add(listener); }
  off(name,listener) { if (name === "response" && this.listeners.delete(listener)) this.detached++; }
}

for (const row of fixture.cases) test(row.name, async () => {
  const generated = resolve(import.meta.dirname,"🗑️generated");
  await mkdir(generated,{recursive:true});
  const stage = await mkdtemp(join(generated,"root-probe-"));
  const page = new FakePage(row);
  try {
    for (const file of fixture.files) {
      const absolute = join(stage,...file.path.split("/"));
      await mkdir(join(absolute,".."),{recursive:true});
      await writeFile(absolute,file.text);
    }
    const url = new URL(fixture.mount,fixture.origin);
    const stageFile = async pathname => {
      const relative = pathname === fixture.mount ? "index.html" : pathname.slice(fixture.mount.length);
      return fixture.files.some(file=>file.path === relative) ? join(stage,...relative.split("/")) : undefined;
    };
    const action = () => openParentControlledPageV1(page,{url,mount:fixture.mount,stageFile});
    if (row.expected === "pass") {
      const evidence = await action();
      expect(evidence.parentWorker).toBe("/sw.js");
      expect(evidence.files).toHaveLength(fixture.files.length);
      for (const [index,file] of fixture.files.entries()) {
        const observed = evidence.files[index];
        expect(validRow(observed),JSON.stringify(validRow.errors)).toBe(true);
        expect(observed.sha256).toBe(expectedHash(file.text));
        expect(observed.bytes).toBe(Buffer.byteLength(file.text));
        expect(observed.status).toBe(200);
      }
    } else await expect(action()).rejects.toThrow(row.expected);
    expect(page.visits).toEqual([fixture.origin+"/",fixture.origin+fixture.mount]);
    expect(page.detached).toBe(1);
    expect(page.listeners.size).toBe(0);
  } finally { await rm(stage,{recursive:true,force:true}); }
});
