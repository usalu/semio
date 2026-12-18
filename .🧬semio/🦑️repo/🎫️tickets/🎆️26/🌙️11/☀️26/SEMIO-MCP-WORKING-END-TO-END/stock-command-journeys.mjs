import assert from "node:assert/strict";
import { copyFile, mkdtemp, writeFile } from "node:fs/promises";
import { join } from "node:path";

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
  "draw-layer": {
    pluginId: "draw",
    appId: "s.draw.drawing@1/*#editor",
    kind: "s.draw.drawing@1/*#editor",
    command: "addLayer",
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

export async function runGuestMutation(name, runId, call, { evidenceDirectory } = {}) {
  assert(Object.hasOwn(cases, name), `Unknown journey ${name}`);
  const { pluginId, appId, kind, command } = cases[name];
  const capabilityId = `${pluginId}.${appId}.cmd.${command}`;
  const artifactId = `${name}-${runId}`;
  const workset = name === "bim-workset" ? `MCP verification ${runId}` : undefined;
  const input = name === "draw-layer" ? { kind: "shape:rect" } : workset === undefined ? {} : { kind: "workset", name: workset };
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
  const before = workset === undefined && name !== "draw-layer" ? undefined : await call("artifact_snapshot", { artifactId });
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
  let drawOracleDirectory;
  if (name === "draw-layer") {
    const after = await call("artifact_snapshot", { artifactId });
    const repeat = await call("artifact_snapshot", { artifactId });
    const snapshot = result => {
      assert.equal(result.artifactId, artifactId);
      return ["packBase64", "sprBase64"].map(key => {
        const value = result.untrusted.content[key];
        assert.equal(typeof value, "string");
        const bytes = Buffer.from(value, "base64");
        assert(bytes.length > 0 && bytes.toString("base64") === value, `invalid ${key}`);
        return bytes;
      });
    };
    const original = snapshot(before), committed = snapshot(after), stable = snapshot(repeat);
    assert(!original[0].equals(committed[0]), "the committed artifact Pack must change");
    assert(committed.every((bytes, index) => bytes.equals(stable[index])), "the committed snapshot must be stable on reread");
    if (evidenceDirectory) {
      drawOracleDirectory = await mkdtemp(join(evidenceDirectory, "draw-oracle-"));
      await Promise.all([
        writeFile(join(drawOracleDirectory, "before.pack"), original[0], { flag: "wx" }),
        writeFile(join(drawOracleDirectory, "after.pack"), committed[0], { flag: "wx" }),
        copyFile(new URL("./draw-oracle.fixture.json", import.meta.url), join(drawOracleDirectory, "expect.json")),
      ]);
    }
  }
  return { capabilityId, revisions, publisher: { pluginId, appId }, modelProvenance: "unreported", persistedWorkset: workset !== undefined, ...(name === "draw-layer" ? { snapshotChanged: true, semanticLayerVerified: false, ...(drawOracleDirectory ? { drawOracleDirectory } : {}) } : {}) };
}
