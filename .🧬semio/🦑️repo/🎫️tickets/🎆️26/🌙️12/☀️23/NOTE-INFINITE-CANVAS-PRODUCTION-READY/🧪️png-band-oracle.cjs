const fs=require("fs"),assert=require("assert"),{PNG}=require("pngjs");
const fixture=JSON.parse(fs.readFileSync("🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🎟️work/🧪️tests/🔣️.json"));
for(const c of fixture.cases){const expected=c.rgba?Buffer.from(c.rgba):Buffer.from(Array.from({length:c.width*c.height*4},(_,i)=>(i*c.patternMultiplier)%256));const stride=c.width*4,bands=[];for(let row=0;row<c.height;row++)bands.push(expected.subarray(row*stride,(row+1)*stride));const decoded=PNG.sync.read(PNG.sync.write({width:c.width,height:c.height,data:Buffer.concat(bands)}));assert.deepStrictEqual(decoded.data,expected);}
console.log("PNGJS band fixture: "+fixture.cases.length+" cases");

const Ajv=require("ajv"),base="🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🎟️work/🧪️tests/",bands=JSON.parse(fs.readFileSync(base+"🧵️band.json")),schema=JSON.parse(fs.readFileSync(base+"🧵️band.schema.json"));
assert(new Ajv().validate(schema,bands));for(const c of bands.cases){const stride=c.width*4,valid=c.bytes>0&&c.bytes%stride===0&&c.bytes/stride<=bands.maxRows&&c.bytes<=stride*c.height;assert.strictEqual(valid,c.accept)}console.log("AJV band admission fixture: "+bands.cases.length+" cases");
