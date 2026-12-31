const fs = require("fs");
const {createRequire} = require("module");
const Ajv = createRequire(process.cwd() + "/package.json")("ajv");
const dir = __dirname;
const root = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const modelSchema = JSON.parse(fs.readFileSync(root + "🧬️schema/📸️snapshot/⚡️model/🔣️.json", "utf8"));
const referenceSchema = JSON.parse(fs.readFileSync(root + "🧬️schema/🔺️diff/🧊️reference/🔣️.json", "utf8"));
const defs = {Door:modelSchema.$defs.Door, DoorPatch:referenceSchema.$defs.DoorPatch, DoorRows:referenceSchema.$defs.DoorRows};
const ajv = new Ajv({strict:false});
const cases = JSON.parse(fs.readFileSync(dir + "/door-schema-cases.json", "utf8"));
for (const [name, value, expected] of [["Door",cases.door,true],["Door",cases.badDoor,false],["DoorRows",cases.rows,true],["DoorRows",{modified:[{height_m:2}]},false],["DoorRows",{inserted:[{index:0,row:{...cases.door,extra:true}}]},false]]) {
 const validate = ajv.compile({$defs:defs, $ref:"#/$defs/" + name});
 if (validate(value) !== expected) throw Error(name + " unexpected result: " + JSON.stringify(validate.errors));
}
console.log("Ajv: five door schema cases passed");

const fixture = JSON.parse(fs.readFileSync(root + "🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json", "utf8")).completeModel;
const validateModel = ajv.compile(modelSchema);
const absent = {...fixture}; delete absent.doors;
for (const [label, model] of [["absent",absent],["empty",{...fixture,doors:[]}],["populated",{...fixture,doors:[cases.door]}]]) {
 if (!validateModel(model)) throw Error(label + ": " + JSON.stringify(validateModel.errors));
}
console.log("Ajv: absent, empty and populated model inputs passed");
