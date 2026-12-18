type CatalogPorts<T, H, P, S, R> = Readonly<{
 live: (host: H, phase: P, selection: S, body: (receipt: R, phase: P) => Promise<T>) => Promise<T>;
 mixed: (host: H, phase: P, selection: S, body: (phase: P) => Promise<T>) => Promise<T>;
 publishLive: (host: H, phase: P, receipt: R) => Promise<unknown>;
}>;

/** 🔏️ Publishes the selected catalog before its connected journey while preserving its owner scope. */
export function withConnectedCatalogV1<T, H, P, S, R>(fresh: boolean, host: H, phase: P, selection: S, ports: CatalogPorts<T, H, P, S, R>, consume: (phase: P) => Promise<T>): Promise<T> {
 if (fresh) return ports.mixed(host, phase, selection, consume);
 return ports.live(host, phase, selection, async (receipt, actual) => { await ports.publishLive(host, actual, receipt); return consume(actual); });
}

/** 🏭️ Requires the PDF factory in the held selected source roster. */
export function connectedPdfFactoryGroupsV1(selection: readonly {pluginId:string}[], roster: (ids: ReadonlySet<string>) => readonly {plugin:string}[]): string[] {
 const groups = roster(new Set(selection.map(row => row.pluginId))).map(row => row.plugin);
 if (!groups.includes("stdio-pdf")) throw new Error("Held source must declare the PDF factory group");
 return groups;
}
