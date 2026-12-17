import Ajv from "ajv";
import schema from "../../../../../../../✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-ifc-geometry/🧬️schema/🔣️.json";
const validate = new Ajv({strict:true}).compile(schema);
for (const [value, expected] of [[{geometryId:"geometry-1"},true],[{},false],[{geometryId:""},false],[{geometryId:"x".repeat(257)},false],[{geometryId:"x",productId:"p"},false]] as const) if (validate(value)!==expected) throw Error(JSON.stringify(value));
console.log("Ajv checked 5 explicit geometry selection cases");
