import {readFile} from "node:fs/promises";
import assert from "node:assert/strict";
import {Document,NodeIO} from "@gltf-transform/core";
import {validateBytes} from "gltf-validator";
const law=JSON.parse(await readFile("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/🧩️composite/🎞️animation/morph-fixture.json","utf8"));
const document=new Document(),buffer=document.createBuffer();
const accessor=(type,values)=>document.createAccessor().setType(type).setArray(new Float32Array(values)).setBuffer(buffer);
const primitive=document.createPrimitive().setAttribute("POSITION",accessor("VEC3",[0,0,0,1,0,0,0,1,0]));
for(const delta of [[0,0,0,0,0,0.2,0,0,0],[0,0,0,0,0,0,0,0,0.4]]) primitive.addTarget(document.createPrimitiveTarget().setAttribute("POSITION",accessor("VEC3",delta)));
const mesh=document.createMesh().addPrimitive(primitive).setWeights(law.meshWeights);
const node=document.createNode().setMesh(mesh).setWeights(law.nodeWeights);document.createScene().addChild(node);
const input=accessor("SCALAR",law.times),output=accessor("SCALAR",law.samples);
const sampler=document.createAnimationSampler().setInput(input).setOutput(output).setInterpolation("LINEAR");
document.createAnimation().addSampler(sampler).addChannel(document.createAnimationChannel().setSampler(sampler).setTargetNode(node).setTargetPath("weights"));
const io=new NodeIO();
for(const samples of [law.samples,law.editedSamples]){
 output.setArray(new Float32Array(samples));const bytes=await io.writeBinary(document);
 const report=await validateBytes(bytes,{format:"glb"});assert.equal(report.issues.numErrors,0,JSON.stringify(report.issues.messages));
 const decoded=await io.readBinary(bytes);const channel=decoded.getRoot().listAnimations()[0].listChannels()[0];
 assert.equal(channel.getTargetPath(),"weights");assert.deepEqual(Array.from(channel.getSampler().getInput().getArray()),law.times);
 assert.deepEqual(Array.from(channel.getSampler().getOutput().getArray()),samples);
 assert.equal(channel.getTargetNode().getMesh().listPrimitives()[0].listTargets().length,2);
}
console.log("glTF Transform round-tripped initial and edited morph samples; Khronos validator reported zero errors.");
