export type RetainedServeIdentityV1 = Readonly<{
  version: 1;
  cut: string;
  plugin: string;
  package: string;
  componentSha256: string;
  browserReceiptSha256: string;
}>;
type HeldCut = Readonly<{ digest: string; recheck: () => Promise<void> }>;
type HeldProduct = Readonly<{ identity: RetainedServeIdentityV1; recheck: () => Promise<void>; stage: () => Promise<void> }>;
type Channel = Readonly<{ request: (plugin: string) => Promise<void> }>;

type Ports = Readonly<{
  holdCut: <T>(digest: string, body: (cut: HeldCut) => Promise<T>) => Promise<T>;
  holdBoot: <T>(cut: HeldCut, body: (product: HeldProduct) => Promise<T>) => Promise<T>;
  holdFrontend: <T>(cut: HeldCut, body: () => Promise<T>) => Promise<T>;
  withProduct: (cut: HeldCut, plugin: string, body: (product: HeldProduct) => Promise<void>) => Promise<boolean>;
  admitMaterialization: (signal: AbortSignal, body: () => Promise<void>) => Promise<void>;
  materializeFrontend: (cut: HeldCut, plugin: string, signal: AbortSignal) => Promise<void>;
  withDemand: <T>(request: (plugin: string) => Promise<void>, body: (channel: Channel) => Promise<T>) => Promise<T>;
  serve: <T>(cut: HeldCut, channel: Channel, ready: (identity: RetainedServeIdentityV1) => Promise<void>) => Promise<T>;
  onReady: () => void;
}>;

/** 🔒️ Models the owner scopes for a retained, no-Cargo browser service. */
export async function retainedServeProofV1<T>(expected: RetainedServeIdentityV1, selected: ReadonlyMap<string, RetainedServeIdentityV1>, signal: AbortSignal, ports: Ports): Promise<T> {
  const check = (actual: RetainedServeIdentityV1, wanted: RetainedServeIdentityV1) => {
    const hash = /^[a-f0-9]{64}$/u;
    if (!actual || !hash.test(actual.cut) || !hash.test(actual.componentSha256) || !hash.test(actual.browserReceiptSha256) || !actual.plugin || !actual.package) throw Error("closed retained identity required");
    if (actual.version !== 1 || actual.cut !== wanted.cut || actual.plugin !== wanted.plugin || actual.package !== wanted.package || actual.componentSha256 !== wanted.componentSha256 || actual.browserReceiptSha256 !== wanted.browserReceiptSha256)
      throw Error("exact retained product identity required");
  };
  signal.throwIfAborted();
  const selectedBoot = selected.get(expected.plugin);
  if (!selectedBoot) throw Error("selected boot required");
  check(selectedBoot, expected);
  return ports.holdCut(expected.cut, async (cut) => {
    if (cut.digest !== expected.cut) throw Error("exact retained cut required");
    await cut.recheck();
    return ports.holdBoot(cut, async (boot) => {
      check(boot.identity, expected);
      await boot.recheck();
      return ports.holdFrontend(cut, async () => {
        const request = async (plugin: string) => {
          signal.throwIfAborted();
          const wanted = selected.get(plugin);
          if (!wanted || wanted.cut !== expected.cut || wanted.plugin !== plugin) throw Error("unselected component");
          const stage = async (product: HeldProduct) => {
            check(product.identity, wanted);
            await cut.recheck();
            await product.recheck();
            await product.stage();
            await product.recheck();
            await cut.recheck();
          };
          if (await ports.withProduct(cut, plugin, stage)) return;
          await ports.admitMaterialization(signal, async () => {
            signal.throwIfAborted();
            await cut.recheck();
            await ports.materializeFrontend(cut, plugin, signal);
            await cut.recheck();
          });
          if (!(await ports.withProduct(cut, plugin, stage))) throw Error("retained lazy product required");
        };
        let acknowledged = false;
        const result = await ports.withDemand(request, (channel) =>
          ports.serve(cut, channel, async (identity) => {
            signal.throwIfAborted();
            if (acknowledged) throw Error("duplicate ready");
            check(identity, expected);
            await cut.recheck();
            await boot.recheck();
            acknowledged = true;
            ports.onReady();
          }),
        );
        if (!acknowledged) throw Error("verified ready required");
        await boot.recheck();
        await cut.recheck();
        return result;
      });
    });
  });
}
