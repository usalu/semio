import assert from "node:assert/strict";

const cases = {
  "note-grid": {
    pluginId: "note",
    appId: "s.note.note@1/*#editor",
    kind: "s.note.note@1/*#editor",
    command: "setGridVisible",
  },
  "bim-workset": {
    pluginId: "bim",
    appId: "s.bim.model@1/*#editor",
    kind: "s.bim.model",
    command: "createEntity",
  },
};

export function verifyGuestMutation(command, artifactId, prepared, invoked) {
  assert.equal(invoked.status, "SUCCEEDED");
  assert.deepEqual(invoked.revisionBefore, prepared.expectedRevision);
  assert.equal(invoked.revisionBefore.artifactId, artifactId);
  assert.equal(invoked.revisionAfter.artifactId, artifactId);
  const before = invoked.revisionBefore.cursor;
  const after = invoked.revisionAfter.cursor;
  assert.match(String(before), /^\d+$/u);
  assert.match(String(after), /^\d+$/u);
  assert(BigInt(after) > BigInt(before), "the document revision must advance");
  const report = invoked.untrusted.content;
  assert.equal(report.previewedAction, command);
  assert.match(String(report.documentOps), /^[1-9]\d*$/u);
  return { before, after };
}

export async function runGuestMutation(name, runId, call) {
  assert(Object.hasOwn(cases, name), `Unknown journey ${name}`);
  const { pluginId, appId, kind, command } = cases[name];
  const capabilityId = `${pluginId}.${appId}.cmd.${command}`;
  const artifactId = `${name}-${runId}`;
  const workset = name === "bim-workset" ? `MCP verification ${runId}` : undefined;
  const input = workset === undefined ? {} : { kind: "workset", name: workset };
  const created = await call("artifact_create", { artifactId, kind });
  assert.equal(created.status, "SUCCEEDED");
  assert.equal(created.artifactId, artifactId);
  assert.equal(created.kind, kind);
  assert.equal(created.pluginId, pluginId);
  assert.equal(created.appId, appId);
  assert.equal(typeof created.jobId, "string");
  assert(created.jobId.length > 0);
  const opened = await call("artifact_open", { artifactId });
  assert.equal(opened.artifactId, artifactId);
  assert.equal(opened.sessionDocument?.pluginId, pluginId);
  assert.equal(opened.sessionDocument?.appId, appId);
  const before = workset === undefined ? undefined : await call("artifact_snapshot", { artifactId });
  const definition = await call("capabilities_describe", { capabilityId });
  assert.equal(definition.id, capabilityId);
  assert.equal(definition.owner?.pluginId, pluginId);
  const prepared = await call("action_prepare", {
    capabilityId, target: { artifactRef: artifactId, pluginId, appId }, input,
    context: { locale: "en", terminology: "native" },
  });
  assert.equal(prepared.capabilityId, capabilityId);
  assert.equal(typeof prepared.preparedHandle, "string");
  assert(prepared.preparedHandle.length > 0);
  const invoked = await call("action_invoke", {
    preparedActionHandle: prepared.preparedHandle, expectedRevision: prepared.expectedRevision,
  });
  assert.equal(invoked.capabilityId, capabilityId);
  const revisions = verifyGuestMutation(command, artifactId, prepared, invoked);
  if (workset !== undefined) {
    const after = await call("artifact_snapshot", { artifactId });
    const spr = result => Buffer.from(result.untrusted.content.sprBase64, "base64");
    const original = spr(before);
    const committed = spr(after);
    assert(original.length > 0 && !original.includes(workset));
    assert(committed.length > original.length && committed.includes(workset));
  }
  return { capabilityId, revisions, publisher: { pluginId, appId }, modelProvenance: "unreported", persistedWorkset: workset !== undefined };
}
