import assert from "node:assert/strict";

/** 🧬 Compares stable IFC element identity and semantic properties. */
export function assertUnchangedElements(before, after) {
  assert.ok(Array.isArray(before) && before.length > 0 && Array.isArray(after), "A nonempty semantic element snapshot is required");
  for (const rows of [before, after]) {
    assert.ok(rows.every(row => row && typeof row.id === "string" && row.id && typeof row.type === "string" && row.properties && typeof row.properties === "object"));
    assert.equal(new Set(rows.map(row => row.id)).size, rows.length, "Duplicate element identity");
  }
  assert.deepEqual(after, before, "Element identity or semantic state changed after cancellation");
}

/** ⌨️ Reaches a visible cancel control through Tab and activates it with the keyboard. */
export async function keyboardCancel({ press, focused, visibleFocus, maxTabs = 100 }) {
  for (let i = 0; i < maxTabs; i++) {
    await press("Tab");
    if (await focused()) {
      assert.ok(await visibleFocus(), "Cancel control lacks visible keyboard focus");
      await press("Enter");
      return;
    }
  }
  throw Error("Cancel control is unreachable by keyboard");
}

/** ⏳ Observes three increasing determinate percentages for the active import. */
export async function observeImportProgressV1({ read, wait, polls }) {
  const values = [];
  for (let attempt = 0; attempt < polls; attempt++) {
    const sample = await read();
    if (sample !== null) {
      assert.match(sample, /^(?:[0-9]|[1-9][0-9]|100)$/u, "Invalid accessible import percentage");
      const percent = Number(sample);
      if (percent > (values.at(-1) ?? -1)) values.push(percent);
      if (values.length === 3) return values;
    }
    await wait();
  }
  throw Error("The import progress bar did not advance through three percentage values: " + values.join(", "));
}
