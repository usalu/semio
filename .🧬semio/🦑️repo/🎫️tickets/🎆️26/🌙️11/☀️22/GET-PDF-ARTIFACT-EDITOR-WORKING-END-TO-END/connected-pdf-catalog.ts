type CatalogPorts<T, H, P, S, R> = Readonly<{
 live: (host: H, phase: P, selection: S, body: (receipt: R, phase: P) => Promise<T>) => Promise<T>;
 retained: (host: H, phase: P, selection: S, body: (receipt: R, phase: P, publish: () => Promise<void>) => Promise<T>) => Promise<T>;
 publishLive: (host: H, phase: P, receipt: R) => Promise<unknown>;
}>;

/** 🔏️ Publishes the selected catalog before its connected journey while preserving its owner scope. */
export function withConnectedCatalogV1<T, H, P, S, R>(fresh: boolean, host: H, phase: P, selection: S, ports: CatalogPorts<T, H, P, S, R>, consume: (phase: P) => Promise<T>): Promise<T> {
 if (fresh) return ports.retained(host, phase, selection, async (_receipt, actual, publish) => { await publish(); return consume(actual); });
 return ports.live(host, phase, selection, async (receipt, actual) => { await ports.publishLive(host, actual, receipt); return consume(actual); });
}
