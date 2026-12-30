const fs=require("fs"),assert=require("assert"),Ajv=require("ajv");
const cases=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖋️ink-canvas-render/🧩️ink-preview/🎬️media.json","utf8"));
const schema={type:"array",minItems:8,maxItems:8,uniqueItems:true,items:{type:"object",additionalProperties:false,required:["lang","media","hasData","expected"],properties:{lang:{enum:["en","de"]},media:{enum:["audio","video"]},hasData:{type:"boolean"},expected:{type:"string",minLength:1}}}};
assert(new Ajv().validate(schema,cases));
const expected={en:{audio:["Audio data missing","Audio playback unavailable"],video:["Video data missing","Video playback unavailable"]},de:{audio:["Audiodaten fehlen","Audiowiedergabe nicht verfügbar"],video:["Videodaten fehlen","Videowiedergabe nicht verfügbar"]}};
for(const c of cases)assert.strictEqual(c.expected,expected[c.lang][c.media][Number(c.hasData)]);
assert.strictEqual(new Set(cases.map(c=>[c.lang,c.media,c.hasData].join(":"))).size,8);
console.log("AJV media status: 8 cases");

const download=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖋️ink-canvas-render/🧩️ink-preview/📎️download.json","utf8"));
const downloadSchema={type:"array",minItems:2,maxItems:2,items:{type:"object",additionalProperties:false,required:["label","german","lines"],properties:{label:{type:"string",minLength:1},german:{type:"boolean"},lines:{type:"array",minItems:2,maxItems:2,items:{type:"string",minLength:1}}}}};
assert(new Ajv().validate(downloadSchema,download));
for(const c of download)assert.deepStrictEqual(c.lines,[c.label,c.german?"nicht verfügbar":"unavailable"]);
assert.strictEqual(new Set(download.map(c=>c.german)).size,2);
console.log("AJV download fallback: 2 cases");
