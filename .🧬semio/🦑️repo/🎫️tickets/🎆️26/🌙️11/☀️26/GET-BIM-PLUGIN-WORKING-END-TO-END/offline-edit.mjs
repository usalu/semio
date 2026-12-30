import assert from "node:assert/strict";

/** 🧱 Requires one new wall and preserves every prior element's identity and properties. */
export function assertOneNewWall(before, after) {
  assert.ok(Array.isArray(before) && before.length && Array.isArray(after), "Nonempty semantic snapshots required");
  const index = rows => { const map=new Map(); for(const row of rows){assert.ok(row && typeof row.id==="string" && row.id && typeof row.type==="string" && row.properties && typeof row.properties==="object");assert.ok(!map.has(row.id),"Duplicate element identity");map.set(row.id,row);} return map; };
  const old=index(before), now=index(after);
  for(const [id,row] of old)assert.deepEqual(now.get(id),row,`Existing element changed or disappeared: ${id}`);
  const added=[...now.values()].filter(row=>!old.has(row.id));
  assert.equal(added.length,1,"Expected exactly one added element");assert.equal(added[0].type,"IfcWall","Added element must be a wall");
}

/** 📴 Executes one offline edit and always reconnects before verifying the same saved document after reload. */
export async function offlineEditGate(ports) {
  const before=await ports.semantic("before"), storageBefore=await ports.storage();
  assert.ok(Array.isArray(storageBefore) && storageBefore.length>0,"No baseline saved document");
  let saved;
  try {
    await ports.offline(true);
    assert.equal(await ports.online(),false,"Browser did not enter offline mode");
    await ports.edit();
    saved=await ports.waitSaved(storageBefore);
    assert.ok(saved && typeof saved.key==="string" && saved.key && typeof saved.sha256==="string" && /^[a-f0-9]{64}$/u.test(saved.sha256),"No committed local archive observed");
    const previous=storageBefore.filter(row=>row.key===saved.key);
    assert.equal(previous.length,1,"Saved document identity was not present before outage");
    const baseline = previous[0];
    assert.match(baseline.sha256, /^[a-f0-9]{64}$/u);
    assert.notEqual(saved.sha256, baseline.sha256, "Saved archive did not change");
    if (baseline.revision !== undefined || saved.revision !== undefined) {
      assert.ok(Number.isSafeInteger(baseline.revision) && baseline.revision > 0
        && Number.isSafeInteger(saved.revision) && saved.revision > baseline.revision, "Saved library revision did not advance");
    }
    assert.equal(await ports.online(),false,"Browser reconnected before save");
  } finally { await ports.offline(false); }
  assert.equal(await ports.online(),true,"Browser did not reconnect");
  const after=await ports.semantic("after");assertOneNewWall(before,after);
  await ports.reload();
  const reopened=await ports.semantic("reopened");assertOneNewWall(before,reopened);assert.deepEqual(reopened,after,"Reopened model differs from saved edit");
  await ports.verifySaved(saved);
  return saved;
}
