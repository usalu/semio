import assert from "node:assert/strict";
import { runInNewContext } from "node:vm";
import { Database } from "bun:sqlite";
import cases from "./wgpu-group-source-capability.cases.json";

const root = new URL("../../../../../../../", import.meta.url);
const renderer = new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/", root);
const worker = await Bun.file(new URL("🎯️targets/🧊️wgpu/🎞️frame-worker/🟦️.ts", renderer)).text();
const shell = await Bun.file(new URL("🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs", renderer)).text();
const door = (name: string) => {
  const expression = worker.match(new RegExp("\\)\\." + name + " = \\(\\) =>\\s+([^;]+);"))?.[1];
  assert(expression, name);
  return expression;
};
const reload = door("semioWgpuCanReloadPluginGroup");
const db = new Database(":memory:");
try {
  const oracle = db.query(`SELECT CASE WHEN ?1 OR ?2 OR ?3 OR ?4 OR ?5 THEN 1 ELSE 0 END AS reload,
    CASE WHEN NOT ?8 AND (?6 OR ?7) THEN 1 ELSE 0 END AS observe`);
  for (const row of cases) {
    const observed = oracle.get(...[row.bundled, row.explicit, row.admitted, row.hub, row.storeRecords, row.configured, row.cachedStore, row.hubScoped].map(Number)) as { reload: number; observe: number };
    assert.deepEqual(observed, { reload: Number(row.reload), observe: Number(row.observe) }, row.name);
    const signals = {
      workerCatalog: row.bundled ? {} : undefined, explicitPluginModules: row.explicit ? [{}] : undefined, admittedPluginModules: { size: Number(row.admitted) },
      hubPluginGenerationAvailable: row.hub, dynamicExtensionRecords: { size: Number(row.storeRecords) }, browserExtensionStoreConfigured: row.configured,
    };
    assert.equal(runInNewContext(reload, signals), row.reload, row.name);
    assert.equal(runInNewContext(door("semioWgpuExtensionStoreConfigured"), signals), row.configured, row.name);
  }
} finally { db.close(); }
assert.match(shell, /let observe_store_group = group_members\.is_some\(\) && !task\.hub_scoped\s+&& \(semio_renderer_wgpu_program_bridge::browser_extension_store_configured\(\)/);
assert.match(shell, /if \(prepared\.is_scoped\(\) \|\| prepared\.contains_store\(&ids\) \|\| observe_store_group\) && granting_order\.is_none\(\)/);
console.log(`${cases.length} portable sources verified against SQLite, Worker capability doors, and Rust admission routing`);
