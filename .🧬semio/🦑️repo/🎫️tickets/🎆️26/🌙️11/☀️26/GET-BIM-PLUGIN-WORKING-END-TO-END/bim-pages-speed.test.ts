/** 🧪️ Checks ordering, failure propagation and listener cleanup without a browser. */
import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { get } from "node:http";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { closeStaticSite, serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { measure, previewCoverageV1 } from "./bim-pages-speed.ts";
import vectors from "./bim-preview-speed-vectors.json";

test("runs the models sequentially and closes the site after failures", async () => {
  const seen: string[] = [];
  let origin = "", active = false;
  const ticket = dirname(fileURLToPath(import.meta.url));
  const measurements = join(ticket, "🗑️generated", "speed-process-test");
  const status = await measure(ticket, measurements, {
    open: async site => { const host = await serveStaticSite(site); origin = host.origin; return host; },
    close: closeStaticSite,
    run: async (url, model, out) => {
      expect(active).toBe(false);
      active = true;
      expect(url).toBe(origin);
      expect(out).toBe(join(measurements, `${model}.json`));
      expect((await fetch(`${url}/bim-editor-speed.ts`)).status).toBe(200);
      seen.push(model);
      active = false;
      if (model === "office") throw Error("fixture failure");
      return 1;
    },
  });
  expect(status).toBe(1);
  expect(seen).toEqual(["house", "office", "empty"]);
  const attempt = new Promise((resolve, reject) => get(origin, { agent: false }, resolve).once("error", reject));
  await expect(attempt).rejects.toThrow();
});

test("requires a passing report for every model when the speed processes succeed", async () => {
  const parent = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
  await mkdir(parent, { recursive: true });
  const dir = await mkdtemp(join(parent, "speed-gate-test-"));
  const seen: string[] = [];
  try {
    for (const bad of ["none", "missed", "missing", "model"] as const) {
      seen.length = 0;
      const status = await measure(parent, dir, {
        open: serveStaticSite,
        close: closeStaticSite,
        run: async (_origin, model, out) => {
          seen.push(model);
          if (model === "office" && bad === "missing") return 0;
          await Bun.write(out, JSON.stringify({
            model: model === "office" && bad === "model" ? "house" : model,
            missedTargets: model === "office" && bad === "missed" ? ["hover.plan: p95 17 ms, target 16 ms"] : [],
            actions: { "wallPreview.plan": { count: 1, withoutVisibleChange: 0 } },
          }));
          return 0;
        },
      });
      expect(status).toBe(bad === "none" ? 0 : 1);
      expect(seen).toEqual(["house", "office", "empty"]);
      await rm(join(dir, "office.json"), { force: true });
    }
  } finally { await rm(dir, { recursive: true, force: true }); }
});


test("preview coverage follows the neutral model vectors", () => {
  for (const row of vectors.cases) expect(previewCoverageV1(row.model, row.actions)).toBe(row.expected);
});

test("the process gate fails for invisible or uninstrumented required preview", async () => {
  const parent=join(dirname(fileURLToPath(import.meta.url)), "🗑️generated"); await mkdir(parent,{recursive:true}); const dir=await mkdtemp(join(parent,"speed-preview-"));
  try {
    for (const mode of ["visible", "invisible", "missing", "empty-missing"] as const) {
      const status=await measure(parent,dir,{open:serveStaticSite,close:closeStaticSite,run:async (_origin,model,out)=>{
        const actions = (model === "office" && mode === "missing") || (model === "empty" && mode === "empty-missing") ? {} : {"wallPreview.plan":{count:model === "office" && mode === "invisible" ? 0 : 1,withoutVisibleChange:model === "office" && mode === "invisible" ? 8 : 0}};
        await Bun.write(out,JSON.stringify({model,missedTargets:[],actions}));return 0;
      }});
      expect(status).toBe(mode === "invisible" || mode === "missing" ? 1 : 0);
    }
  } finally { await rm(dir,{recursive:true,force:true}); }
});
