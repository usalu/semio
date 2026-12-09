/** 📥️ Selects the editor cores from an aggregate or split component publication. */
export function editorCoreNames(product) {
  const editorCore = /^(semio_hub_stdio_pdf(?:_1_7_editors)?_component)\.core\d*\.wasm$/u;
  const factories = new Set();
  const names = [];
  for (const name of Object.keys(product)) {
    const match = editorCore.exec(name);
    if (!match) continue;
    factories.add(match[1]);
    names.push(name);
  }
  return factories.size === 1 ? names.sort() : [];
}

/** 🧾️ Requires each expected core and every successful browser delivery to match its verified digest. */
export function verifiedCoreReceipts(expected, expectedCores, served) {
  return expectedCores.length > 0 && served !== null && typeof served === "object" && !Array.isArray(served) && Object.keys(served).length === expectedCores.length && expectedCores.every(name => {
    if (!Array.isArray(served[name])) return false;
    const successful = served[name].filter(receipt => receipt?.status === 200 || receipt?.browserStatus === 200);
    return successful.length > 0 && successful.every(receipt => receipt.status === 200 && receipt.browserStatus === 200 && receipt.fulfilled === true && !receipt.error && receipt.hash === expected[name]);
  });
}
