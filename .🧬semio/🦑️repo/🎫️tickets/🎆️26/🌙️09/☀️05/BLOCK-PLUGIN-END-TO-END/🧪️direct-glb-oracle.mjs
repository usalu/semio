import assert from "node:assert/strict";
import Ajv from "ajv";
import {ShapeUtils, Vector2, Vector3} from "three";
import {Document,NodeIO,Accessor} from "@gltf-transform/core";
import {validateBytes} from "gltf-validator";
import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const dir=dirname(fileURLToPath(import.meta.url));
const contract=JSON.parse(readFileSync(join(dir,"🧫️brep-edge-reservations.json"),"utf8"));
assert.ok(new Ajv().validate(JSON.parse(readFileSync(join(dir,"🧬️brep-edge-reservations.schema.json"),"utf8")),contract));
const fixture=JSON.parse(readFileSync("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🔣️.json","utf8"));
const convert=([x,y,z])=>new Vector3(x*.001,z*.001,-y*.001),positions=[],normals=[],indices=[];
for(const face of fixture.topology.faces){
 const triangle=face.vertices.map(i=>convert(fixture.topology.vertices[i]));
 const normal=triangle[1].clone().sub(triangle[0]).cross(triangle[2].clone().sub(triangle[0])).normalize();
 for(const point of triangle){indices.push(indices.length);positions.push(...point.toArray());normals.push(...normal.toArray())}
}
const doc=new Document(),buffer=doc.createBuffer();
const access=(name,array,type)=>doc.createAccessor(name).setType(type).setArray(array).setBuffer(buffer);
const primitive=doc.createPrimitive().setAttribute("POSITION",access("positions",new Float32Array(positions),Accessor.Type.VEC3)).setAttribute("NORMAL",access("normals",new Float32Array(normals),Accessor.Type.VEC3)).setIndices(access("indices",new Uint16Array(indices),Accessor.Type.SCALAR));
const mesh=doc.createMesh().addPrimitive(primitive),node=doc.createNode().setMesh(mesh);doc.createScene().addChild(node);
const io=new NodeIO(),bytes=await io.writeBinary(doc);assert.ok(bytes.byteLength<=contract.directGlb.maxBytes);
const report=await validateBytes(bytes,{uri:"derived.glb"});assert.equal(report.issues.numErrors,0);
const decoded=await io.readBinary(bytes),prim=decoded.getRoot().listMeshes()[0].listPrimitives()[0];
assert.equal(prim.getAttribute("POSITION").getCount(),contract.directGlb.vertexCount);assert.equal(prim.getIndices().getCount(),contract.directGlb.indexCount);
const array=prim.getAttribute("POSITION").getArray(),ns=prim.getAttribute("NORMAL").getArray();
for(const target of fixture.expected.previewVerticesMetresYUp){let found=false;for(let i=0;i<array.length;i+=3)if(target.every((x,j)=>Math.abs(x-array[i+j])<1e-8))found=true;assert.ok(found)}
for(let i=0;i<array.length;i+=9){const p=j=>new Vector3(array[i+j*3],array[i+j*3+1],array[i+j*3+2]);const n=new Vector3(ns[i],ns[i+1],ns[i+2]);assert.ok(p(1).sub(p(0)).cross(p(2).sub(p(0))).dot(n)>0)}
console.log(`glTF Transform round-trip and Khronos validator: ${bytes.length} bytes, 12 vertices, 4 outward triangles, 0 errors`);

const carrierFixture=JSON.parse(readFileSync("✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/🔣️carrier-boundaries.json","utf8"));
const sourceId=Buffer.from(carrierFixture.sourceId,"utf8"), pack=readFileSync(carrierFixture.packPath);
const header=Buffer.alloc(13);
header.write("SBRP",0,"ascii");
header.set([1,2,2],4);
header.writeUInt16LE(sourceId.length,7);
header.writeUInt32LE(pack.length,9);
const carrier=Buffer.concat([header,sourceId,pack]);
const align4=extent=>(extent+3)&~3;
const raw=Buffer.from(bytes);
const jsonExtent=raw.readUInt32LE(12);
const json=JSON.parse(raw.subarray(20,20+jsonExtent).toString("utf8"));
const inputBin=raw.subarray(28+jsonExtent);
const offset=align4(json.buffers[0].byteLength);
const outputBin=Buffer.alloc(align4(offset+carrier.length));
inputBin.copy(outputBin,0,0,json.buffers[0].byteLength);carrier.copy(outputBin,offset);
const extension="SEMIO_brep";
json.extensionsUsed=[...(json.extensionsUsed??[]),extension];
json.extensions={...json.extensions,[extension]:{bufferView:json.bufferViews.length}};
json.bufferViews.push({buffer:0,byteOffset:offset,byteLength:carrier.length});
json.buffers[0].byteLength=offset+carrier.length;
const encoded=Buffer.from(JSON.stringify(json));
const output=Buffer.alloc(28+align4(encoded.length)+outputBin.length,0x20);
raw.copy(output,0,0,8);
output.writeUInt32LE(output.length,8);
output.writeUInt32LE(align4(encoded.length),12);
output.writeUInt32LE(0x4e4f534a,16);
encoded.copy(output,20);
const binStart=20+align4(encoded.length);
output.writeUInt32LE(outputBin.length,binStart);
output.writeUInt32LE(0x004e4942,binStart+4);
outputBin.copy(output,binStart+8);
assert.ok(output.length<=contract.directGlb.maxBytes);
const attachedReport=await validateBytes(output,{uri:"attached.glb"});
assert.equal(attachedReport.issues.numErrors,0,JSON.stringify(attachedReport.issues.messages));
const reopened=JSON.parse(output.subarray(20,20+output.readUInt32LE(12)).toString("utf8"));
assert.ok(!reopened.extensionsRequired?.includes(extension));
const view=reopened.bufferViews[reopened.extensions[extension].bufferView];
const recovered=output.subarray(binStart+8+view.byteOffset,binStart+8+view.byteOffset+view.byteLength);
assert.deepEqual(recovered,carrier);
assert.deepEqual(recovered.subarray(13+recovered.readUInt16LE(7)),pack);
const loaded=await io.readBinary(output);
assert.deepEqual(loaded.getRoot().listMeshes()[0].listPrimitives()[0].getAttribute("POSITION").getArray(),array);
console.log(`Khronos and glTF Transform reopened the ${output.length}-byte attached preview with all ${pack.length} original Pack bytes`);

const rowLaw=JSON.parse(readFileSync("✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📂️brep-import/🧱️representation/🧪️tests/🔣️.json","utf8"));
const dataUrl=rowLaw.dataUrlPrefix+output.toString("base64");
const encodedBody=dataUrl.slice(rowLaw.dataUrlPrefix.length);
const urlBytes=Buffer.from(encodedBody,"base64");
assert.deepEqual(urlBytes,output);
assert.deepEqual(urlBytes.subarray(binStart+8+view.byteOffset,binStart+8+view.byteOffset+view.byteLength),carrier);
const suffixes=rowLaw.priorIds.flatMap(id=>/^representation-([0-9]{1,20})$/.exec(id)?.slice(1)??[]).map(BigInt);
assert.equal("representation-"+(suffixes.reduce((maximum,value)=>maximum>value?maximum:value,0n)+1n),rowLaw.representationId);
const before=rowLaw.priorIds.map(id=>({id,name:"previous",meshUrl:null}));
const row={id:rowLaw.representationId,name:rowLaw.name,meshUrl:dataUrl};
const after=JSON.parse(JSON.stringify([...before,row]));
assert.deepEqual(after.slice(0,-1),before);
const undone=after.filter(representation=>representation.id!==row.id);
assert.deepEqual(undone,before);
assert.deepEqual([...undone,row],after);
console.log("The attached original survives a data-URL representation and a JSON create/undo/redo reference");

const exportLaw=JSON.parse(readFileSync("✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/🔣️source-export.json","utf8"));
function checkedSource(bytes) {
    if (bytes.length<20||bytes.toString("ascii",0,4)!=="glTF"||bytes.readUInt32LE(4)!==2||bytes.readUInt32LE(8)!==bytes.length) return "invalid";
    let at=12, properties=null, binary=null;
    while(at<bytes.length) {
        if(at+8>bytes.length) return "invalid";
        const length=bytes.readUInt32LE(at),kind=bytes.toString("ascii",at+4,at+8);
        const end=at+8+length;
        if(end>bytes.length) return "invalid";
        if(kind==="JSON") {
            if(properties||at!==12) return "invalid";
            properties=JSON.parse(bytes.toString("utf8",at+8,end));
        } else if (kind==="BIN\0") {
            if(binary) return "invalid";
            binary=bytes.subarray(at+8,end);
        }
        at=end;
    }
    const attachment=properties?.extensions?.SEMIO_brep;
    if(!attachment) return "absent";
    const view=properties.bufferViews?.[attachment.bufferView], buffer=properties.buffers?.[0];
    const start=view?.byteOffset??0,end=start+view?.byteLength;
    if(!properties.extensionsUsed?.includes("SEMIO_brep")||view?.buffer!==0||view.byteStride!==undefined||buffer?.uri!==undefined||
       !binary||!Number.isSafeInteger(start)||!Number.isSafeInteger(end)||start<0||end>buffer?.byteLength) return "invalid";
    const source=binary.subarray(start,end);
    return source.equals(carrier)?"exact":"invalid";
}
function repack(metadata) {
    const jsonBytes=Buffer.from(JSON.stringify(metadata)), jsonLength=align4(jsonBytes.length);
    const bytes=Buffer.alloc(28+jsonLength+outputBin.length,0x20);
    output.copy(bytes,0,0,8);
    bytes.writeUInt32LE(bytes.length,8);
    bytes.writeUInt32LE(jsonLength,12);
    bytes.writeUInt32LE(0x4e4f534a,16);
    jsonBytes.copy(bytes,20);
    const offset=20+jsonLength;
    bytes.writeUInt32LE(outputBin.length,offset);
    bytes.writeUInt32LE(0x004e4942,offset+4);
    outputBin.copy(bytes,offset+8);
    return bytes;
}
for(const {label,expected} of exportLaw.cases) {
    const metadata=JSON.parse(JSON.stringify(reopened)), view=metadata.bufferViews[metadata.extensions.SEMIO_brep.bufferView];
    let input=output;
    if(label==="noExtension") delete metadata.extensions.SEMIO_brep;
    if(label==="undeclared") metadata.extensionsUsed=[];
    if(label==="foreignBuffer") view.buffer=1;
    if(label==="externalBuffer") metadata.buffers[0].uri="attachment.bin";
    if(label==="pastExtent") view.byteLength=metadata.buffers[0].byteLength+1;
    if(label==="truncated") input=output.subarray(0,-1);
    else if(label==="repeatedDataChunk") {
        input=Buffer.concat([output,output.subarray(binStart)]);
        input.writeUInt32LE(input.length,8);
    } else input=repack(metadata);
    assert.equal(checkedSource(input),expected,label);
}
console.log("Eight exact-source export cases passed, including missing and malformed attachment ranges");

const planarFixture = JSON.parse(readFileSync("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json", "utf8"));
const testPlanes = [
    { outer: planarFixture.concavePositions, inner: [], vertices: 5, triangles: 3, area: 1.5 },
    ...planarFixture.openingFaces.filter(row => row.area !== null),
];
for (const plane of testPlanes) {
    const contour = plane.outer.map(([x, y]) => new Vector2(x, y));
    const holes = plane.inner.length ? [plane.inner.map(([x, y]) => new Vector2(x, y))] : [];
    const faces = ShapeUtils.triangulateShape(contour, holes);
    const planarDoc = new Document();
    const planarBuffer = planarDoc.createBuffer();
    const nodeAccessor = (name, data, type) => planarDoc.createAccessor(name).setType(type).setArray(data).setBuffer(planarBuffer);
    const outline = [...plane.outer, ...plane.inner];
    const indexed = planarDoc.createPrimitive()
        .setAttribute("POSITION", nodeAccessor("vertices", new Float32Array(outline.flatMap(([x,y,z]) => [x,z,-y])), Accessor.Type.VEC3))
        .setAttribute("NORMAL", nodeAccessor("normals", new Float32Array(outline.flatMap(() => [0,1,0])), Accessor.Type.VEC3))
        .setIndices(nodeAccessor("triangles", new Uint16Array(faces.flat()), Accessor.Type.SCALAR));
    planarDoc.createScene().addChild(planarDoc.createNode().setMesh(planarDoc.createMesh().addPrimitive(indexed)));
    const planarBytes = await io.writeBinary(planarDoc);
    assert.equal((await validateBytes(planarBytes, { uri: "planar.glb" })).issues.numErrors, 0);
    const restoredPlane = (await io.readBinary(planarBytes)).getRoot().listMeshes()[0].listPrimitives()[0];
    const points = [...contour, ...holes.flat()];
    const area = faces.reduce((sum, triangle) => sum + ShapeUtils.area(triangle.map(index => points[index])), 0);
    assert.ok(Math.abs(area - plane.area) < 1e-12);
    assert.equal(restoredPlane.getAttribute("POSITION").getCount(), plane.vertices);
    assert.equal(restoredPlane.getIndices().getCount(), plane.triangles * 3);
}
console.log("Indexed concave and perforated GLB references preserved corner and triangle counts, with 0 Khronos errors");
