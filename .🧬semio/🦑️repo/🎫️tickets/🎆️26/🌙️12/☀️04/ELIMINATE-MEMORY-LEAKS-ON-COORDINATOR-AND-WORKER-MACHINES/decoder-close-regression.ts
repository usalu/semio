/** 🎬 Runs the pre-fix decodeOneMp4Frame body and the live one against the same failing stub VideoDecoder and prints how many decoders each leaves open. */
const records: { closed: boolean }[] = [];
const install = (fail: string) => {
  const scope = globalThis as unknown as Record<string, unknown>;
  scope.window = globalThis;
  scope.document = { createElement: () => ({ getContext: () => ({ drawImage() {} }), toDataURL: () => "data:," }) };
  scope.EncodedVideoChunk = class { constructor(readonly init: unknown) {} };
  scope.VideoDecoder = class {
    readonly record = { closed: false };
    constructor(readonly init: { output: (frame: unknown) => void; error: (error: unknown) => void }) { records.push(this.record); }
    configure() { if (fail === "configure") throw new Error("configure failed"); }
    decode() { if (fail === "decode") throw new Error("decode failed"); this.init.output({ codedWidth: 2, codedHeight: 2, close() {} }); }
    flush() { return fail === "flush" ? Promise.reject(new Error("flush failed")) : Promise.resolve(); }
    close() { this.record.closed = true; }
  };
};
const track = { width: 2, height: 2, codec: "avc1" as const, description: new Uint8Array([1, 0x42, 0, 0x1e]), samples: [{ offset: 0, size: 1, timestampMs: 0, isSync: true }, { offset: 1, size: 1, timestampMs: 33, isSync: false }] };
async function previousDecodeOneMp4Frame(targetIndex: number) {
  const scope = globalThis as unknown as { VideoDecoder: new (init: unknown) => { configure(c: unknown): void; decode(c: unknown): void; flush(): Promise<void>; close(): void }; EncodedVideoChunk: new (init: unknown) => unknown };
  await new Promise<void>((resolve, reject) => {
    const decoder = new scope.VideoDecoder({ output: (frame: { close(): void }) => frame.close(), error: reject });
    decoder.configure({});
    for (let i = 0; i <= targetIndex; i += 1) decoder.decode(new scope.EncodedVideoChunk({}));
    decoder.flush().then(() => { decoder.close(); resolve(); }, reject);
  });
}
const { decodeOneMp4Frame } = await import(process.argv[2]!);
for (const [name, run] of [["previous", (i: number) => previousDecodeOneMp4Frame(i)], ["current", (i: number) => decodeOneMp4Frame(track, new Uint8Array(2), i)]] as const) {
  records.length = 0;
  for (const fail of ["none", "configure", "decode", "flush"]) {
    install(fail);
    await run(1).catch(() => {});
  }
  console.log(`${name}: ${records.filter((record) => !record.closed).length} of ${records.length} decoders left open`);
}
