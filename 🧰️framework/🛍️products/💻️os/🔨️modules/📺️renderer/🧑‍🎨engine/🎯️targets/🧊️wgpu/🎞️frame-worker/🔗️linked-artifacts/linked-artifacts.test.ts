import { expect, test, vi } from "vitest";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { createWgpuLinkedReadsV1, offerWgpuLinkedRead } from "../../🐚️plugin-bridge/🔗️linked-read/🟦️.ts";

const world = vi.hoisted(() => ({ plugins: new Map<string, unknown>(), host: vi.fn(), activate: vi.fn() }));
vi.mock("../🧵️state/🟦️.ts", () => ({ typedMediaPlugins: world.plugins, onDemandActivator: { request: world.activate } }));
vi.mock("../📦️assets-and-host-io/🟦️.ts", () => ({ requestHostIo: world.host }));

test("a kept EPW is activated, restored, exported and retired without replacing the caller", async () => {
  const { installWgpuLinkedArtifacts, retireWgpuLinkedArtifacts } = await import("./🟦️.ts");
  const pack = new TextEncoder().encode("weather snapshot"), log: string[] = [];
  const appId = "s.stdio.epw@energyplus/*#editor";
  const handle = {
    manifest: { apps: [{ id: appId, dialect: { artifactKind: "s.stdio.epw", standard: "energyplus", subset: "*" }, io: { artifactSchema: "stdio.epw" } }] },
    createApp: async () => { log.push("create"); return 8; },
    destroyApp: async () => { log.push("destroy"); },
    loadAppDocumentArchive: async () => { log.push("load"); },
    readAppDocumentIdentity: async () => ({ appInstanceId: 8, parentDocumentId: "weather", baseRevision: "3" }),
    submitMediaExport: async (_id: number, _port: string, document: string, revision: bigint) => ({ app_instance_id: 8, parent_document_id: document, operation_id: 1n, base_revision: revision, generation: 1n }),
    pollMediaExport: async (_id: number, operation: unknown) => ({ handle: operation, state: "complete", applied_progress: 1n, checkpoint_available: false, mime_type: "application/vnd.semio.pack", total_bytes: BigInt(pack.length), detail: "", descriptor: [] }),
    takeMediaExportChunk: async (_id: number, operation: unknown) => ({ handle: operation, data: pack.slice(), terminal: true }),
    cancelMediaExport: async () => {},
  };
  world.plugins.clear();
  world.activate.mockImplementation(async () => { log.push("activate"); world.plugins.set("stdio-binary", handle); });
  const archive = encodeDocumentArchiveBytes({ parent_pack: [1], parent_spr: [], members: [] } as never);
  const catalog = { documents: [{ documentId: "weather", schema: "stdio.epw", name: "weather.epw", storage: "folder", target: "/weather", admittedAtMs: 1, surface: { pluginId: "stdio-binary", appId } }] };
  world.host.mockImplementation(async (request: string) => JSON.stringify(JSON.parse(request).op === "local-catalog-read" ? catalog : { status: 200, bodyBase64: Buffer.from(archive).toString("base64") }));
  installWgpuLinkedArtifacts();
  let answer: unknown;
  const owner = createWgpuLinkedReadsV1("energy", { capture: () => ({ complete: async (outcome) => { answer = outcome; } }), publish: () => {}, report: (_, error) => { throw error; } });
  const link = new TextEncoder().encode(JSON.stringify({ target: { artifactId: "weather", dialect: handle.manifest.apps[0]!.dialect }, pin: { kind: "head" }, role: "weather" }));
  try {
    owner.admit(7, "energy", "editor");
    expect(offerWgpuLinkedRead(7, { tag: "link-resolve", val: { req: 1n, link } })).toBe(true);
    for (let i = 0; i < 100 && answer === undefined; i++) await new Promise(resolve => setTimeout(resolve, 5));
    expect(answer).toEqual({ ok: pack });
    expect(log).toEqual(["activate", "create", "load", "destroy"]);
  } finally { owner.retire(7); retireWgpuLinkedArtifacts(); world.plugins.clear(); }
});

test("retiring the caller during the folder read never creates a hidden actor", async () => {
  const { installWgpuLinkedArtifacts, retireWgpuLinkedArtifacts } = await import("./🟦️.ts");
  const createApp = vi.fn(), appId = "s.stdio.epw@energyplus/*#editor";
  world.plugins.set("stdio-binary", { createApp, manifest: { apps: [{ id: appId, dialect: { artifactKind: "s.stdio.epw", standard: "energyplus", subset: "*" }, io: { artifactSchema: "stdio.epw" } }] } });
  let release!: (value: string) => void, entered!: () => void;
  const reading = new Promise<void>(resolve => { entered = resolve; });
  const catalog = { documents: [{ documentId: "weather", schema: "stdio.epw", name: "weather.epw", storage: "folder", target: "/weather", admittedAtMs: 1, surface: { pluginId: "stdio-binary", appId } }] };
  world.host.mockImplementation((request: string) => { if (JSON.parse(request).op === "local-catalog-read") return Promise.resolve(JSON.stringify(catalog)); entered(); return new Promise<string>(resolve => { release = resolve; }); });
  installWgpuLinkedArtifacts();
  const complete = vi.fn();
  const owner = createWgpuLinkedReadsV1("energy", { capture: () => ({ complete }), publish: () => {}, report: () => {} });
  const link = new TextEncoder().encode(JSON.stringify({ target: { artifactId: "weather", dialect: { artifactKind: "s.stdio.epw", standard: "energyplus", subset: "*" } }, pin: { kind: "head" }, role: "weather" }));
  try {
    owner.admit(7, "energy", "editor");
    offerWgpuLinkedRead(7, { tag: "link-resolve", val: { req: 2n, link } });
    await reading;
    owner.retire(7);
    const archive = encodeDocumentArchiveBytes({ parent_pack: [1], parent_spr: [], members: [] } as never);
    release(JSON.stringify({ status: 200, bodyBase64: Buffer.from(archive).toString("base64") }));
    await new Promise(resolve => setTimeout(resolve, 20));
    expect(createApp).not.toHaveBeenCalled();
    expect(complete).not.toHaveBeenCalled();
  } finally { owner.retire(7); retireWgpuLinkedArtifacts(); world.plugins.clear(); }
});
