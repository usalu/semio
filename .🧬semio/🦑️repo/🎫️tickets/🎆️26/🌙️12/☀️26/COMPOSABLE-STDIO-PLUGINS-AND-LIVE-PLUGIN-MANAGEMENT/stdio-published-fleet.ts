import assert from "node:assert/strict";

export type StdioPublishedApp = {
  readonly id: string;
  readonly role: string;
  readonly dialect: { readonly artifactKind: string };
};

export type StdioPublishedOwner = {
  readonly pluginId: string;
  readonly apps: readonly StdioPublishedApp[];
  readonly activationKinds: readonly string[];
};

export type StdioEditorCatalogue = {
  readonly editorApps: readonly string[];
  readonly editorCount: number;
  readonly formatCount: number;
};

/** 🧾️ Compares shipped descriptors with the neutral stdio catalogue. */
export function verifyStdioPublishedFleet(owners: readonly StdioPublishedOwner[], catalogue: StdioEditorCatalogue): void {
  const editors = new Set<string>();
  const viewers = new Set<string>();
  const kindOwners = new Map<string,string>();
  for (const owner of owners) {
    assert(owner.apps.length > 0 && owner.apps.length <= 40, `${owner.pluginId}: app count exceeds the shipped fleet boundary`);
    const opened = new Set<string>();
    for (const app of owner.apps) {
      assert(app.role === "editor" || app.role === "viewer", `${owner.pluginId}: unexpected app role`);
      const delimiter = app.id.indexOf("@");
      assert(delimiter > 0 && app.id.slice(0,delimiter) === app.dialect.artifactKind && app.id.endsWith("#" + app.role), `${owner.pluginId}: app ID does not match its dialect and role`);
      const bucket = app.role === "editor" ? editors : viewers;
      assert(!bucket.has(app.id), `${app.id}: multiple published owners`);
      bucket.add(app.id);
      opened.add(app.dialect.artifactKind);
    }
    assert.deepEqual([...owner.activationKinds].sort(), [...opened].sort(), `${owner.pluginId}: activation does not match its apps`);
    for (const kind of opened) {
      assert(!kindOwners.has(kind), `${kind}: multiple published owners`);
      kindOwners.set(kind,owner.pluginId);
    }
  }
  assert.equal(new Set(catalogue.editorApps).size,catalogue.editorCount,"neutral editor catalogue count");
  assert.deepEqual([...editors].sort(), [...catalogue.editorApps].sort(),"published editor roster");
  assert.deepEqual([...viewers].sort(), catalogue.editorApps.map(id => id.replace(/#editor$/u,"#viewer")).sort(),"published viewer roster");
  assert.equal(kindOwners.size,catalogue.formatCount,"published format count");
}
