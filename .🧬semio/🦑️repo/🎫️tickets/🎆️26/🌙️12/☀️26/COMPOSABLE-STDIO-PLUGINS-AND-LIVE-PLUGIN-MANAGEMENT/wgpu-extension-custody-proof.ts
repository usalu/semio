import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { installWgpuDynamicExtensionDoor, type WgpuDynamicExtensionDoorHost } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧩️dynamic-extension/🟦️.ts";
import cases from "./wgpu-extension-custody.cases.json";
import installedFixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
const record = JSON.stringify({ ...installedFixture, extensionId: "fixture", version: "2.0.0" });
const oracle = new Database(":memory:");
const agrees = oracle.query<{ accepted: number }, [string, string, string | null]>("select (?1 = 'fixture' and ?2 = '2.0.0' and ?3 is null) accepted");
try {
  for (const row of [...cases].sort((a, b) => Number(a.accepted) - Number(b.accepted))) {
    const host: WgpuDynamicExtensionDoorHost = {};
    let owner = "previous", retired = 0, discarded = 0;
    installWgpuDynamicExtensionDoor(host, async () => {
      if (row.failure === "prepare") throw new Error("prepare failed");
      return {
        handle: "candidate",
        manifest: { pluginId: row.identity, version: row.version },
        publish() { if (row.failure === "publish") throw new Error("publish failed"); owner = "candidate"; },
        async dispose() { discarded++; },
      };
    }, async () => { retired++; owner = ""; });
    const admission = host.semioWgpuInstallExtension!(record);
    const accepted = Boolean(agrees.get(row.identity, row.version, row.failure)?.accepted);
    assert.equal(accepted, row.accepted, row.name);
    if (accepted || row.failure === "publish") {
      const lease = await admission;
      assert.equal(lease.handle, "candidate", row.name);
      assert.equal(owner, "previous", row.name);
      if (accepted) lease.commit();
      else {
        assert.throws(() => lease.commit(), /publish failed/);
        await lease.cancel();
      }
    } else await assert.rejects(admission, row.name);
    assert.equal(owner, accepted ? "candidate" : "previous", row.name);
    assert.equal(retired, 0, row.name);
    assert.equal(discarded, accepted || row.failure === "prepare" ? 0 : 1, row.name);
  }

  const host: WgpuDynamicExtensionDoorHost = {};
  let entered!: () => void, finish!: () => void, discarded = 0, published = 0, retired = 0;
  const preparing = new Promise<void>(resolve => { entered = resolve; });
  const held = new Promise<void>(resolve => { finish = resolve; });
  installWgpuDynamicExtensionDoor(host, async () => {
    entered();
    await held;
    return {
      handle: "candidate", manifest: { pluginId: "fixture", version: "2.0.0" },
      publish() { published++; }, async dispose() { discarded++; },
    };
  }, async () => { retired++; });
  const install = host.semioWgpuInstallExtension!(record);
  const refused = assert.rejects(install);
  await preparing;
  const retire = host.semioWgpuRetireExtension!("fixture");
  finish();
  await refused;
  await retire;
  assert.deepEqual([published, discarded, retired], [0, 1, 1]);
  const awaitingShell = await host.semioWgpuInstallExtension!(record);
  await host.semioWgpuRetireExtension!("fixture");
  assert.throws(() => awaitingShell.commit(), /settled/);
  assert.deepEqual([published, discarded, retired], [0, 2, 2]);
  const superseded = await host.semioWgpuInstallExtension!(record);
  const replacement = await host.semioWgpuInstallExtension!(record);
  assert.throws(() => superseded.commit(), /settled/);
  replacement.commit();
  assert.deepEqual([published, discarded, retired], [1, 3, 2]);
  console.log("The production extension door passed five SQLite-backed custody cases plus retirement and supersession before shell publication");
} finally { oracle.close(); }
