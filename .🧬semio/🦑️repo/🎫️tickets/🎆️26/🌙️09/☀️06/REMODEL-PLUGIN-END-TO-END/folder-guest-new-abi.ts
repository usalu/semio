/** 🎟️ Mirrors the shard activation adoption boundary for a ticket-only direct guest. */
export async function activateFolderGuest(createActorApi: (...args: any[]) => Promise<any>, owner: any, admission: any, returned: Promise<unknown>[], held: unknown[]) {
  let open = true, adopted = false;
  const acquire = () => {
    if (!open || adopted) throw Error("original-bootstrap.activation-acquisition-unavailable");
    adopted = true;
    return { admission, returned: {
      succeed: () => owner.succeed(admission),
      receipt: (value: unknown) => { returned.push(owner.receive(admission, value)); },
      hold: (value: unknown) => { held.push(value); returned.push(owner.hold(admission, value)); },
    } };
  };
  try {
    const guest = await createActorApi("folder-wire-ticket-probe", 1n, acquire, () => BigInt(Math.floor(performance.now() * 1000)), async (url: string) => WebAssembly.compileStreaming(fetch(url)));
    if (!adopted) throw Error("original-bootstrap.admission-not-adopted");
    return guest;
  } finally {
    open = false;
    if (!adopted) await owner.returnClosed(admission, true);
  }
}
