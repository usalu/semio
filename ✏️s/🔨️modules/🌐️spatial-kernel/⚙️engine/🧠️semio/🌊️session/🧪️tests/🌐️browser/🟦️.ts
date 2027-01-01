/** 🌐️ Portable geometry lifetime laws exercised against the actual browser Wasm instance. */
import { strict as assert } from "node:assert";
import fixture from "../🧫️fixtures/🏷️session-lifetime/🔣️.json";
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json";
import cylinder from "../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cylinder.json";
import cube from "../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json";
import differenceFixture from "../../🔀️exact-difference/🧪️tests/🔣️.json";
import previewFixture from "../../🖼️exact-preview/🧪️tests/🔣️.json";
import retirementFixture from "../🧫️fixtures/🧹️retirement/🔣️.json";
import { SemioGeometrySession, type BrowserGeometrySession } from "../../🟦️.ts";
function exactCylinderGlb(): Uint8Array<ArrayBuffer> {
  const encoder = new TextEncoder();
  const attachment = encoder.encode(JSON.stringify(cylinder));
  const meshBytes = 36;
  const binaryLength = meshBytes + attachment.byteLength;
  const metadata = encoder.encode(JSON.stringify({
    asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0 }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }],
    accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [0, 0, 0], max: [0, 0, 0] }],
    buffers: [{ byteLength: binaryLength }], bufferViews: [
      { buffer: 0, byteLength: meshBytes },
      { buffer: 0, byteOffset: meshBytes, byteLength: attachment.byteLength },
    ],
    extensionsUsed: ["SEMIO_brep"], extensions: { SEMIO_brep: { bufferView: 1 } },
  }));
  const aligned = (size: number) => Math.ceil(size / 4) * 4;
  const metadataLength = aligned(metadata.byteLength);
  const binaryHeader = 20 + metadataLength;
  const bytes = new Uint8Array(binaryHeader + 8 + aligned(binaryLength));
  const header = new DataView(bytes.buffer);
  header.setUint32(0, 0x46546c67, true);
  header.setUint32(4, 2, true);
  header.setUint32(8, bytes.byteLength, true);
  header.setUint32(12, metadataLength, true);
  header.setUint32(16, 0x4e4f534a, true);
  bytes.fill(32, 20, binaryHeader);
  bytes.set(metadata, 20);
  header.setUint32(binaryHeader, aligned(binaryLength), true);
  header.setUint32(binaryHeader + 4, 0x004e4942, true);
  bytes.set(attachment, binaryHeader + 8 + meshBytes);
  return bytes;
}
export async function browserSessionLaws(factory:()=>Promise<BrowserGeometrySession>): Promise<void> {
  const validate = new Ajv({ strict:true,allErrors:true }).addKeyword("x-semio-formats").addSchema(schema).getSchema(`${schema.$id}#/$defs/SemioGeometryCloseReceiptV1`)!;
  const sessions = [new SemioGeometrySession(factory), new SemioGeometrySession(factory)] as const;
  const [firstBox,secondBox]=fixture.independentBoxes;
  assert(firstBox&&secondBox,"two independent box fixtures required");
  let failure:unknown;
  try {
    for (const method of ["exportStep","importStep"]) await assert.rejects(sessions[0].invoke(method,{}),/unknown/);
    for (const [index, session] of sessions.entries()) {
      const box = fixture.independentBoxes[index];
      assert(box,"independent box fixture required");
      const { handle } = await session.invoke<{ handle: string }>("box", box);
      const { value } = await session.invoke<{ value: number }>("volume", { shape:handle });
      assert.equal(value, box.volume);
    }
    const exactHandle = await sessions[0].importExactGlb(exactCylinderGlb());
    const volume = await sessions[0].invoke<{ value: number }>("volume", { shape: exactHandle });
    assert(Math.abs(volume.value - 2 * Math.PI) < 1e-10);
    await assert.rejects(sessions[0].importExactGlb(new Uint8Array(28)), /exact|GLB/i);
    await assert.rejects(sessions[0].importExactGlb(new Uint8Array(1048577)), /geometry.exact-glb-size/);
    const topology = new TextEncoder().encode(JSON.stringify(cube));
    const exactStock = await sessions[0].importExactTopology(topology);
    const exactTool = await sessions[0].importExactTopology(topology);
    const translate = (x: number) => new Float64Array([1,0,0,x, 0,1,0,0, 0,0,1,0]);
    const separated = await sessions[0].exactPlacement(exactTool, translate(3));
    const touching = await sessions[0].exactPlacement(exactTool, translate(1));
    assert.equal(await sessions[0].exactSolidsDisjoint(exactStock, separated), true);
    assert.equal(await sessions[0].exactSolidsDisjoint(separated, exactStock), true);
    assert.equal(await sessions[0].exactSolidsDisjoint(exactStock, touching), false);
    assert.equal(await sessions[0].exactSolidsDisjoint(exactStock, exactTool), false);
    await assert.rejects(sessions[0].importExactTopology(new TextEncoder().encode("{}")), /exact|solid|exchange/i);
    const malformedSource = Uint8Array.of(83,66,82,80,1,1,1,2,0,1,0,0,0,105,100,88);
    await assert.rejects(sessions[0].importExactTopologyWithSource(topology, malformedSource), /geometry\.exact-topology-source-mismatch/);
    assert.equal(await sessions[0].exactSolidsDisjoint(exactStock, separated), true);
    const stock = await sessions[0].invoke<{ handle: string }>("box", differenceFixture.stock);
    const cutter = await sessions[0].invoke<{ handle: string }>("box", differenceFixture.tool);
    const phases = new Set<string>();
    const cut = await sessions[0].exactDifference(stock.handle, cutter.handle, { onProgress: receipt => { phases.add(receipt.phase); } });
    assert.deepEqual(phases, new Set(["working", "retiring"]));
    assert.equal((await sessions[0].invoke<{ value: number }>("volume", { shape: cut })).value, differenceFixture.volume);
    const abort = new AbortController();
    await assert.rejects(sessions[0].exactDifference(stock.handle, cutter.handle, {
      signal: abort.signal, onProgress: () => abort.abort(),
    }), /geometry.exact-solid-cancelled/);
    const retried = await sessions[0].exactDifference(stock.handle, cutter.handle);
    assert.equal((await sessions[0].invoke<{ value: number }>("volume", { shape: retried })).value, differenceFixture.volume);
    const away = await sessions[0].exactPlacement(cutter.handle, new Float64Array(differenceFixture.placement.flat()));
    const unchanged = await sessions[0].exactDifference(stock.handle, away);
    const { width, depth, height } = differenceFixture.stock;
    assert.equal((await sessions[0].invoke<{ value: number }>("volume", { shape: unchanged })).value, width * depth * height);
    const boreStock = await sessions[0].invoke<{ handle: string }>("box", previewFixture.stock);
    const boreTool = await sessions[0].invoke<{ handle: string }>("cylinder", previewFixture.tool);
    const borePlacement = await sessions[0].exactPlacement(boreTool.handle, new Float64Array(previewFixture.placement.flat()));
    const bore = await sessions[0].exactDifference(boreStock.handle, borePlacement);
    const boreVolume = await sessions[0].invoke<{ value: number }>("volume", { shape: bore });
    const dimensions = previewFixture.stock;
    const expectedBoreVolume = dimensions.width * dimensions.depth * dimensions.height - Math.PI * previewFixture.tool.radius ** 2 * dimensions.height;
    assert(Math.abs(boreVolume.value - expectedBoreVolume) < 1e-10);
    const borePreview = await sessions[0].previewExact(bore, 0.01);
    assert(borePreview.indices.length > 0);
    assert.deepEqual(new Set(borePreview.triangleSources), new Set([0, 1]));
    assert(borePreview.faceIds.every((face, index) => borePreview.triangleSources[index] === Number(previewFixture.roles[face] === "cutter")));
    assert(borePreview.edgeSeams.some(Boolean));
    const singular = new Float64Array(12);
    await assert.rejects(sessions[0].exactPlacement(cutter.handle, singular), /finite|singular|affine/i);

    await assert.rejects(sessions[0].close({ cancelled:() => true }),/geometry.close-cancelled/);
    await assert.rejects(sessions[0].invoke("box",firstBox),/geometry.session-closed/);
    let turns = 0;
    await sessions[0].close({ maximumItems:retirementFixture.closeGrant.items, onProgress:receipt => {
      assert(validate(receipt),JSON.stringify(validate.errors));
      turns += 1; assert(receipt.items <= retirementFixture.closeGrant.items);assert(receipt.copyBytes>=0 && receipt.capacityBytes>=0 && receipt.releaseBytes>=0);
    } });
    assert(turns > 1);
    await sessions[0].close();
    await assert.rejects(sessions[0].invoke("box", firstBox), /geometry.session-closed/);
    const { handle } = await sessions[1].invoke<{ handle: string }>("box", secondBox);
    assert.equal((await sessions[1].invoke<{ value: number }>("volume", { shape:handle })).value, secondBox.volume);
    const native = await factory();
    const created = JSON.parse(native.brep_invoke("box",JSON.stringify(retirementFixture.box))) as { handle:string };
    for (const grant of retirementFixture.grants.slice(0,2)) {
      const receipt = JSON.parse(native.close_step(grant.items,grant.copyBytes,grant.capacityBytes,grant.releaseBytes,grant.depth));
      assert(validate(receipt),JSON.stringify(validate.errors));
      assert.deepEqual(receipt,{phase:"pending",items:0,copyBytes:0,capacityBytes:0,releaseBytes:0});
      assert.equal(JSON.parse(native.brep_invoke("volume",JSON.stringify({shape:created.handle}))).value,retirementFixture.box.volume);
    }
    native.begin_close();
    let closed = false;
    for (let turn = 0; turn < retirementFixture.maximumSteps; turn += 1) {
      const copy = native.next_close_copy_byte_demand();
      const capacity = native.next_close_capacity_byte_demand(copy);
      const release = native.next_close_release_byte_demand();
      const receipt = JSON.parse(native.close_step(1,copy,capacity,release,native.next_close_depth_demand()));
      assert(validate(receipt),JSON.stringify(validate.errors));
      assert(receipt.items<=1 && receipt.copyBytes<=copy && receipt.capacityBytes<=capacity && receipt.releaseBytes<=release);
      if (receipt.phase === "complete") { closed = true; break; }
    }
    assert(closed && native.terminal_is_empty()); native.free();
    console.log("Semio geometry browser: two portable volumes, independent lifetime, bounded close receipts, cancellation/resume, zero-grant authority preservation, repeated close and terminal refusal passed");
  } catch (error) { failure = error; }
  finally {
    const outcomes = await Promise.allSettled(sessions.map(session => session.close()));
    if (failure) throw failure;
    const refused = outcomes.find(outcome => outcome.status === "rejected");
    if (refused?.status === "rejected") throw refused.reason;
  }
}
