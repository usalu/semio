const fs = require("fs");
const {createRequire} = require("module");
const Ajv = createRequire(process.cwd() + "/package.json")("ajv");
const dir = __dirname;
const lines = fs.readFileSync(dir + "/door-schema.patch", "utf8").split("\n");
const schema = name => JSON.parse(lines.find(line => line.startsWith('+    "' + name + '": ')).slice(1).trim().replace(/,$/, "").replace(/^"[^" ]+": /, ""));
const defs = Object.fromEntries(["Door", "DoorPatch", "DoorRows"].map(name => [name, schema(name)]));
const ajv = new Ajv({strict:false});
const cases = JSON.parse(fs.readFileSync(dir + "/door-schema-cases.json", "utf8"));
for (const [name, value, expected] of [["Door",cases.door,true],["Door",cases.badDoor,false],["DoorRows",cases.rows,true],["DoorRows",{modified:[{height_m:2}]},false],["DoorRows",{inserted:[{index:0,row:{...cases.door,extra:true}}]},false]]) {
 const validate = ajv.compile({$defs:defs, $ref:"#/$defs/" + name});
 if (validate(value) !== expected) throw Error(name + " unexpected result: " + JSON.stringify(validate.errors));
}
console.log("Ajv: five door schema cases passed");

const root = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const modelSchema = JSON.parse(fs.readFileSync(root + "🧬️schema/📸️snapshot/⚡️model/🔣️.json", "utf8"));
modelSchema.$defs.Door = defs.Door;
modelSchema.properties.doors = {type:"array",items:{$ref:"#/$defs/Door"}};
const fixture = JSON.parse(fs.readFileSync(root + "🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json", "utf8")).completeModel;
const validateModel = ajv.compile(modelSchema);
const absent = {...fixture}; delete absent.doors;
for (const [label, model] of [["absent",absent],["empty",{...fixture,doors:[]}],["populated",{...fixture,doors:[cases.door]}]]) {
 if (!validateModel(model)) throw Error(label + ": " + JSON.stringify(validateModel.errors));
}
console.log("Ajv: absent, empty and populated model inputs passed");
