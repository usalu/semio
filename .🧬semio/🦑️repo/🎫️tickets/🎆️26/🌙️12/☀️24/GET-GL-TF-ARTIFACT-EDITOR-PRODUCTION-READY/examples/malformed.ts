// 🧨 Deterministic generator of malformed glTF/GLB fixtures for the MODEL lane. Run: repo tools exec --light bun -- <this file>
import { mkdirSync, writeFileSync, rmSync } from 'node:fs';
import { Document, NodeIO } from '@gltf-transform/core';
import * as gltfValidator from 'gltf-validator';

const TICKET = `${import.meta.dir}/..`;
const OUT = `${TICKET}/fixtures/malformed`;
const enc = new TextEncoder();
const concat = (parts: Uint8Array[]) => {
  const out = new Uint8Array(parts.reduce((s, p) => s + p.length, 0));
  let o = 0;
  for (const p of parts) { out.set(p, o); o += p.length; }
  return out;
};
const padTo4 = (bytes: Uint8Array, fill: number) => concat([bytes, new Uint8Array((4 - (bytes.length % 4)) % 4).fill(fill)]);
const b64 = (bytes: Uint8Array) => Buffer.from(bytes).toString('base64');

const POSITIONS = new Uint8Array(new Float32Array([0, 0, 0, 1, 0, 0, 0, 1, 0]).buffer);
const INDICES = new Uint8Array(new Uint16Array([0, 1, 2]).buffer);
const BIN = padTo4(concat([POSITIONS, INDICES]), 0);

const BASE = {
  asset: { version: '2.0', generator: 'semio-malformed-fixtures' }, scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0 }],
  meshes: [{ primitives: [{ attributes: { POSITION: 0 }, indices: 1 }] }],
  accessors: [
    { bufferView: 0, componentType: 5126, count: 3, type: 'VEC3', min: [0, 0, 0], max: [1, 1, 0] },
    { bufferView: 1, componentType: 5123, count: 3, type: 'SCALAR' },
  ],
  bufferViews: [{ buffer: 0, byteOffset: 0, byteLength: 36 }, { buffer: 0, byteOffset: 36, byteLength: 6 }],
  buffers: [{ byteLength: 44 }],
};
const mutate = (fn: (j: any) => void): string => {
  const j = structuredClone(BASE) as any;
  fn(j);
  return JSON.stringify(j);
};
const withBufferUri = (uri: string, bytes: Uint8Array) => mutate((j) => { j.buffers[0] = { uri, byteLength: bytes.length }; });

function chunk(type: string, data: Uint8Array, lengthOverride?: number): Uint8Array {
  const out = new Uint8Array(8 + data.length), dv = new DataView(out.buffer);
  dv.setUint32(0, lengthOverride ?? data.length, true);
  out.set(enc.encode(type), 4);
  out.set(data, 8);
  return out;
}
type GlbOptions = { magic?: string; version?: number; totalLength?: number; jsonType?: string; jsonLength?: number; unpaddedJson?: boolean };
function glb(json: string | Uint8Array, bin: Uint8Array | null, o: GlbOptions = {}): Uint8Array {
  const raw = typeof json === 'string' ? enc.encode(json) : json;
  const jsonBytes = o.unpaddedJson ? raw : padTo4(raw, 0x20);
  const chunks = [chunk(o.jsonType ?? 'JSON', jsonBytes, o.jsonLength)];
  if (bin) chunks.push(chunk('BIN\0', bin));
  const body = concat(chunks);
  const header = new Uint8Array(12), dv = new DataView(header.buffer);
  header.set(enc.encode(o.magic ?? 'glTF'), 0);
  dv.setUint32(4, o.version ?? 2, true);
  dv.setUint32(8, o.totalLength ?? 12 + body.length, true);
  return concat([header, body]);
}

type Defect = { file: string; format: 'glb' | 'gltf'; defect: string; description: string; bytes: Uint8Array };
const VALID = glb(BASE_JSON(), BIN);
function BASE_JSON(): string { return JSON.stringify(BASE); }

const cases: Defect[] = [
  { file: 'empty.glb', format: 'glb', defect: 'empty-file', description: 'The file has zero bytes, so there is no GLB header.', bytes: new Uint8Array(0) },
  { file: 'truncated-header.glb', format: 'glb', defect: 'truncated-header', description: 'The file ends inside the 12-byte GLB header.', bytes: VALID.slice(0, 8) },
  { file: 'truncated-bin-chunk.glb', format: 'glb', defect: 'truncated-chunk', description: 'The file ends inside the BIN chunk while the header still declares the full length.', bytes: VALID.slice(0, VALID.length - 20) },
  { file: 'wrong-magic.glb', format: 'glb', defect: 'wrong-magic', description: 'The first four bytes are "glTX" instead of "glTF".', bytes: glb(BASE_JSON(), BIN, { magic: 'glTX' }) },
  { file: 'unsupported-version.glb', format: 'glb', defect: 'wrong-container-version', description: 'The GLB container version is 1; only version 2 exists.', bytes: glb(BASE_JSON(), BIN, { version: 1 }) },
  { file: 'length-field-too-large.glb', format: 'glb', defect: 'wrong-total-length', description: 'The header declares 100 bytes more than the file contains.', bytes: glb(BASE_JSON(), BIN, { totalLength: VALID.length + 100 }) },
  { file: 'length-field-too-small.glb', format: 'glb', defect: 'wrong-total-length', description: 'The header declares a length that ends before the first chunk header.', bytes: glb(BASE_JSON(), BIN, { totalLength: 14 }) },
  { file: 'json-chunk-length-overflow.glb', format: 'glb', defect: 'wrong-chunk-length', description: 'The JSON chunk declares 1 MiB while the file is a few hundred bytes long.', bytes: glb(BASE_JSON(), BIN, { jsonLength: 1 << 20 }) },
  { file: 'json-chunk-not-4-aligned.glb', format: 'glb', defect: 'misaligned-chunk', description: 'The JSON chunk length is not a multiple of four bytes.', bytes: glb(BASE_JSON() + ' ', BIN, { unpaddedJson: true }) },
  { file: 'first-chunk-not-json.glb', format: 'glb', defect: 'wrong-first-chunk-type', description: 'The first chunk is BIN, but the specification requires JSON first.', bytes: glb(BASE_JSON(), BIN, { jsonType: 'BIN\0' }) },
  { file: 'bin-chunk-missing.glb', format: 'glb', defect: 'missing-bin-chunk', description: 'The buffer has no uri and no BIN chunk supplies its bytes.', bytes: glb(BASE_JSON(), null) },
  { file: 'invalid-utf8-json.glb', format: 'glb', defect: 'invalid-utf8', description: 'The JSON chunk contains the bytes 0xFF 0xFE inside a string.', bytes: glb(concat([enc.encode('{"asset":{"version":"2.0","generator":"'), Uint8Array.of(0xff, 0xfe), enc.encode('"}}')]), null) },
  { file: 'truncated-json.glb', format: 'glb', defect: 'truncated-json', description: 'The JSON text stops in the middle of an object.', bytes: glb('{"asset":{"version":"2.0"', BIN) },
  { file: 'invalid-json-syntax.glb', format: 'glb', defect: 'invalid-json-syntax', description: 'The JSON text contains a double comma.', bytes: glb('{"asset":{"version":"2.0"},,}', BIN) },
  { file: 'json-without-asset.glb', format: 'glb', defect: 'missing-asset', description: 'The document is an empty JSON object; the required asset property is missing.', bytes: glb('{}', null) },
  { file: 'unsupported-asset-version.glb', format: 'glb', defect: 'unsupported-asset-version', description: 'asset.version is "1.0", while the document must declare "2.0".', bytes: glb(mutate((j) => { j.asset.version = '1.0'; }), BIN) },
  { file: 'huge-accessor-count.glb', format: 'glb', defect: 'huge-accessor-count', description: 'accessors[0].count is 4294967295 and would require far more bytes than the buffer holds.', bytes: glb(mutate((j) => { j.accessors[0].count = 4294967295; }), BIN) },
  { file: 'accessor-exceeds-buffer-view.glb', format: 'glb', defect: 'accessor-out-of-bounds', description: 'accessors[0].count is 1000 but its bufferView holds 36 bytes.', bytes: glb(mutate((j) => { j.accessors[0].count = 1000; }), BIN) },
  { file: 'node-cycle.glb', format: 'glb', defect: 'node-cycle', description: 'Node 0 lists node 1 as child and node 1 lists node 0 as child.', bytes: glb(mutate((j) => { j.nodes = [{ children: [1] }, { children: [0] }]; j.scenes[0].nodes = [0]; delete j.scene; }), BIN) },
  { file: 'node-two-parents.glb', format: 'glb', defect: 'node-two-parents', description: 'Node 2 is a child of both node 0 and node 1.', bytes: glb(mutate((j) => { j.nodes = [{ children: [2] }, { children: [2] }, { mesh: 0 }]; j.scenes[0].nodes = [0, 1]; delete j.scene; }), BIN) },
  { file: 'mesh-index-out-of-range.glb', format: 'glb', defect: 'index-out-of-range', description: 'nodes[0].mesh is 9, but the document has one mesh.', bytes: glb(mutate((j) => { j.nodes[0].mesh = 9; }), BIN) },
  { file: 'accessor-index-out-of-range.glb', format: 'glb', defect: 'index-out-of-range', description: 'The POSITION attribute refers to accessor 42, but only three accessors exist.', bytes: glb(mutate((j) => { j.meshes[0].primitives[0].attributes.POSITION = 42; }), BIN) },
  { file: 'bufferview-index-out-of-range.glb', format: 'glb', defect: 'index-out-of-range', description: 'accessors[0].bufferView is 77, but only two buffer views exist.', bytes: glb(mutate((j) => { j.accessors[0].bufferView = 77; }), BIN) },
  { file: 'negative-indices-accessor.glb', format: 'glb', defect: 'negative-index', description: 'primitives[0].indices is -1.', bytes: glb(mutate((j) => { j.meshes[0].primitives[0].indices = -1; }), BIN) },
  { file: 'negative-bufferview-offset.glb', format: 'glb', defect: 'negative-offset', description: 'bufferViews[0].byteOffset is -4.', bytes: glb(mutate((j) => { j.bufferViews[0].byteOffset = -4; }), BIN) },
  { file: 'bufferview-exceeds-buffer.glb', format: 'glb', defect: 'bufferview-out-of-bounds', description: 'bufferViews[1] declares 9999 bytes inside a 44-byte buffer.', bytes: glb(mutate((j) => { j.bufferViews[1].byteLength = 9999; }), BIN) },
  { file: 'index-value-exceeds-vertex-count.glb', format: 'glb', defect: 'index-value-out-of-range', description: 'The index buffer holds the value 9 while the primitive has three vertices.', bytes: glb(BASE_JSON(), concat([POSITIONS, new Uint8Array(new Uint16Array([0, 1, 9]).buffer), new Uint8Array(2)])) },
  { file: 'primitive-without-position.glb', format: 'glb', defect: 'missing-required-attribute', description: 'The primitive has no POSITION attribute.', bytes: glb(mutate((j) => { j.meshes[0].primitives[0].attributes = {}; }), BIN) },
  { file: 'unknown-required-extension.glb', format: 'glb', defect: 'unknown-required-extension', description: 'extensionsRequired names EXT_semio_unknown, which no reader of this standard implements.', bytes: glb(mutate((j) => { j.extensionsUsed = ['EXT_semio_unknown']; j.extensionsRequired = ['EXT_semio_unknown']; }), BIN) },
  { file: 'missing-buffer.gltf', format: 'gltf', defect: 'missing-external-buffer', description: 'buffers[0].uri names missing.bin, which is not part of the input.', bytes: enc.encode(withBufferUri('missing.bin', BIN)) },
  { file: 'bad-base64-buffer.gltf', format: 'gltf', defect: 'bad-base64', description: 'buffers[0].uri is a data URI whose payload is not valid base64.', bytes: enc.encode(withBufferUri('data:application/octet-stream;base64,!!!not-base64!!!', BIN)) },
  { file: 'corrupt-png-image.gltf', format: 'gltf', defect: 'corrupt-image-payload', description: 'images[0] claims image/png, but its payload is four bytes of zeros.', bytes: enc.encode(mutate((j) => {
    j.buffers[0] = { uri: `data:application/octet-stream;base64,${b64(BIN)}`, byteLength: BIN.length };
    j.images = [{ uri: 'data:image/png;base64,AAAAAA==' }];
    j.textures = [{ source: 0 }];
    j.materials = [{ pbrMetallicRoughness: { baseColorTexture: { index: 0 } } }];
    j.meshes[0].primitives[0].material = 0;
  })) },
  { file: 'empty-buffer-uri.gltf', format: 'gltf', defect: 'empty-uri', description: 'buffers[0].uri is the empty string.', bytes: enc.encode(withBufferUri('', BIN)) },
];

const reference = async (io: NodeIO, c: Defect): Promise<string> => {
  try {
    const doc = c.format === 'glb' ? await io.readBinary(c.bytes) : await io.readJSON({ json: JSON.parse(new TextDecoder().decode(c.bytes)), resources: {} } as any);
    return `accepted (${doc.getRoot().listMeshes().length} meshes)`;
  } catch (error) {
    return `rejected: ${String((error as Error).message ?? error).slice(0, 160)}`;
  }
};

async function main() {
  rmSync(OUT, { recursive: true, force: true });
  mkdirSync(OUT, { recursive: true });
  const io = new NodeIO();
  const list: Record<string, unknown>[] = [];
  for (const c of cases) {
    writeFileSync(`${OUT}/${c.file}`, c.bytes);
    const validatorErrors = await gltfValidator.validateBytes(c.bytes).then((r) => r.issues.numErrors, (error) => `throws: ${String(error.message ?? error).slice(0, 120)}`);
    list.push({
      file: c.file, format: c.format, defect: c.defect, description: c.description, bytes: c.bytes.length,
      expected: 'rejected with a diagnostic; never a crash, a hang or an allocation sized by an unchecked count',
      referenceGltfTransform: await reference(io, c),
      referenceValidatorErrors: validatorErrors,
    });
  }
  writeFileSync(`${OUT}/defects.json`, `${JSON.stringify({ count: list.length, fixtures: list }, null, 2)}\n`);
  console.log(`wrote ${list.length} malformed fixtures to ${OUT}`);
  for (const row of list) console.log(`${row.file}\t${row.defect}\tgltf-transform: ${String(row.referenceGltfTransform).slice(0, 90)}\tvalidator-errors: ${row.referenceValidatorErrors}`);
}

await main();
