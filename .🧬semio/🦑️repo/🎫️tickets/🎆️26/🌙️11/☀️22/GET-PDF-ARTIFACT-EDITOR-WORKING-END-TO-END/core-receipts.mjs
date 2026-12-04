export const editorCoreNames = product => Object.keys(product).filter(name => /^semio_hub_stdio_pdf_1_7_editors_component\.core\d*\.wasm$/u.test(name)).sort();

/** 🧾️ Requires each expected core and every successful browser delivery to match its verified digest. */
export function verifiedCoreReceipts(expected, expectedCores, served) {
  return expectedCores.length > 0 && served !== null && typeof served === "object" && !Array.isArray(served) && Object.keys(served).length === expectedCores.length && expectedCores.every(name => {
    if (!Array.isArray(served[name])) return false;
    const successful = served[name].filter(receipt => receipt?.status === 200 || receipt?.browserStatus === 200);
    return successful.length > 0 && successful.every(receipt => receipt.status === 200 && receipt.browserStatus === 200 && receipt.fulfilled === true && !receipt.error && receipt.hash === expected[name]);
  });
}
