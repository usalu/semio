type Receipt = { factory: string; artifact: string; schema: string; hash: string; descriptor: string; capability: string; extension: string; protocol: string };
type Ownership = { localOwner: string; codecs: (Receipt & { owner: string })[]; providers: { owner: string; receipts: Receipt[] }[] };

/** 🏠️ Checks exact receipt ownership before separating local and hosted codecs. */
export function validateNativeOwnership(input: Ownership): { local: string[]; hosted: string[] } {
  const providers = new Map<string, Map<string, Receipt>>();
  for (const provider of input.providers) {
    if (providers.has(provider.owner)) throw Error("Repeated native provider");
    const receipts = new Map<string, Receipt>();
    for (const receipt of provider.receipts) {
      if (receipts.has(receipt.factory)) throw Error("Repeated native receipt");
      receipts.set(receipt.factory, receipt);
    }
    providers.set(provider.owner, receipts);
  }
  const seen = new Set<string>(), local: string[] = [], hosted: string[] = [];
  for (const codec of input.codecs) {
    if (seen.has(codec.factory)) throw Error("Repeated native codec");
    seen.add(codec.factory);
    const receipt = providers.get(codec.owner)?.get(codec.factory);
    if (!receipt || (["artifact", "schema", "hash", "descriptor", "capability", "extension", "protocol"] as const).some(key => receipt[key] !== codec[key])) throw Error("Native codec has no exact owner receipt");
    providers.get(codec.owner)!.delete(codec.factory);
    (codec.owner === input.localOwner ? local : hosted).push(codec.factory);
  }
  if ([...providers.values()].some(receipts => receipts.size)) throw Error("Unselected native receipt");
  return { local, hosted };
}
