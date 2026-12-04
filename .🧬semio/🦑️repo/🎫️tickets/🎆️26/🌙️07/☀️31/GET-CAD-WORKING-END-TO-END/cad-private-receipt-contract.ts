/** 🔐️ Binds a private receipt filename to its producer-specific witness. */
export function privateCadReceiptNamesMatchV1(receipt: string, witness: string): boolean {
  if (receipt === "cad-obj-frozen-component-receipt.json") return /^cad-obj-frozen-component-build(?:-[a-z0-9-]+)?-source-witness\.json$/u.test(witness);
  const match = /^cad-fresh-([a-z0-9-]+)-receipt\.json$/u.exec(receipt);
  return match !== null && witness === `cad-fresh-${match[1]}-source-witness.json`;
}
