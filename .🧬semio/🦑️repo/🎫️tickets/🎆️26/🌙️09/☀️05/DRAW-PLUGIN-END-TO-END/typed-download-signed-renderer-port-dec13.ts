/** 🪪 Rebuilds the exact signed token and attaches its local captured action mailbox. */
function attachSignedTypedDownloadPorts(
  effects: ReturnType<typeof decodeBrowserActorHostEffectsV1>,
  request: (action: "read" | "retire", origin: TypedDownloadOriginWire) => Promise<TypedDownloadReplyWire>,
): readonly Effect[] {
  return effects.map(effect => {
    if (typeof effect !== "object" || !("downloadTypedOperation" in effect)) return effect;
    const { origin: wire, ...metadata } = effect.downloadTypedOperation;
    const origin = Object.freeze({ ...wire, operation: BigInt(wire.operation), generation: BigInt(wire.generation) });
    const exact = (token: TypedDownloadOrigin) => {
      if (token.receiver !== origin.receiver || token.operation !== origin.operation || token.generation !== origin.generation
        || token.sequence !== origin.sequence || token.attempt !== origin.attempt) throw new Error("typed-download.foreign-signed-origin");
      return wire;
    };
    const port: TypedDownloadPort = {
      async read(token) {
        const { result } = await request("read", exact(token));
        if (result.tag === "chunk") return { tag: "chunk", val: Uint8Array.from(result.bytes) };
        if (result.tag === "accepted") throw new Error("typed-download.signed-read-outcome");
        return { tag: result.tag };
      },
      async retire(token) {
        const { result } = await request("retire", exact(token));
        if (result.tag === "chunk" || result.tag === "complete") throw new Error("typed-download.signed-retire-outcome");
        return result.tag;
      },
      async drive() {},
    };
    return { downloadTypedOperation: { ...metadata, origin, port } };
  });
}
