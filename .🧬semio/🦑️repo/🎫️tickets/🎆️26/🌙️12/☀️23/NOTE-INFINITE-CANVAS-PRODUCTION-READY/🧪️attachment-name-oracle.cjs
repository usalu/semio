const fs=require("fs"),assert=require("assert"),Ajv=require("ajv"),path=require("path");
const rows=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🏷️natural-file-save-name/📎️attachment.json","utf8"));
assert(new Ajv().validate({type:"array",minItems:10,items:{type:"object",additionalProperties:false,required:["input","expected"],properties:{input:{type:"string"},expected:{type:"string",minLength:1}}}},rows));
for(const {expected} of rows){assert.strictEqual(path.win32.basename(expected),expected);assert(!/[<>:"|?*\x00-\x1f\x7f\uD800-\uDFFF]/u.test(expected));assert(!/[. ]$/u.test(expected));assert(!/^(?:con|prn|aux|nul|conin\$|conout\$|com[1-9¹²³]|lpt[1-9¹²³])$/iu.test(expected.split(".")[0].trimEnd()));}
console.log("AJV and Node win32 path: "+rows.length+" portable cases");
