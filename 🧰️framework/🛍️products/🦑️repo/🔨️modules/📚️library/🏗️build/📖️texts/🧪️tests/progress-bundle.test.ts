/** 📣️ Build progress remains synchronous when its owner is bundled away from the checkout. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

test("the relocated build-text bundle calls its captured progress owner", async () => {
  const source = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
  const resolved: string[] = [];
  const bundle = await Bun.build({ entrypoints: ["/entry.ts"], target: "bun", splitting: false, plugins: [{ name: "captured", setup(build) {
    build.onResolve({ filter: /.*/ }, args => {
      if (args.path.startsWith("node:")) return { path: args.path, external: true };
      if (args.path !== "/entry.ts") resolved.push(args.path);
      return { path: args.path, namespace: "captured" };
    });
    build.onLoad({ filter: /.*/, namespace: "captured" }, args => {
      if (args.path === "/entry.ts") return { contents: source, loader: "ts" };
      if (args.path.endsWith(".json")) return { contents: '{"messages":{}}', loader: "json" };
      if (args.path.includes("📖️catalog")) return { contents: "export const bindCatalogV1=(id,catalog)=>({id,catalog});", loader: "js" };
      if (args.path.includes("🚨️error")) return { contents: "export const repoErrorV1=()=>new Error();", loader: "js" };
      if (args.path.includes("📣️progress")) return { contents: "export const sayV1=(...values)=>{globalThis.__buildProgress=values};", loader: "js" };
      throw Error("Unexpected captured module: " + args.path);
    });
  } }] });
  expect(bundle.success).toBe(true);
  const module = await import(`data:text/javascript;base64,${Buffer.from(await bundle.outputs[0]!.arrayBuffer()).toString("base64")}`);
  module.sayBuildV1("test-key", { count: 2 }, "warn");
  const observed = (globalThis as any).__buildProgress;
  using db = new Database(":memory:");
  expect(db.query("SELECT ?1 AS owner, ?2 AS key, ?3 AS count, ?4 AS level").get(observed[0].id, observed[1], observed[2].count, observed[3])).toEqual({ owner: "build", key: "test-key", count: 2, level: "warn" });
  expect(resolved.some(path => path.includes("📣️progress"))).toBe(true);
  delete (globalThis as any).__buildProgress;
});

test("the live synchronous adapter delivers the real bilingual catalog event", async () => {
  const { sayBuildV1 } = await import("../🟦️.ts");
  const { withProgressSinkV1 } = await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts");
  const events: unknown[] = [];
  withProgressSinkV1(event => events.push(event), () => sayBuildV1("watch.native.ended", {}, "warn"));
  expect(events).toEqual([{ version: 1, key: "build.watch.native.ended", values: {}, level: "warn" }]);
});
