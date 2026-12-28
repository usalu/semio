import Ajv from "ajv";
import { readFile } from "node:fs/promises";
const path = process.cwd() + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/actor-refresh.json";
const receipt = JSON.parse(await readFile(path, "utf8"));
const schema = {type:"object",required:["scope","clientInstanceId","viewState"],additionalProperties:false,properties:{scope:{type:"object",required:["spaceId","documentId"],additionalProperties:false,properties:{spaceId:{type:"string",minLength:1},documentId:{type:"string",minLength:1}}},clientInstanceId:{type:"string",pattern:"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$"},viewState:{type:"object",required:["locale","terminology","activeModeId","activeToolId","activeUtilityByWindowId","windowId"],properties:{locale:{type:"string"},terminology:{type:"string"},activeModeId:{type:"string"},activeToolId:{type:"string"},activeUtilityByWindowId:{type:"object",additionalProperties:{type:"string"}},windowId:{type:"string"}}}}};
const validate = new Ajv().compile(schema);
if (!validate(receipt)) throw Error(JSON.stringify(validate.errors));
console.log("fixture JSON shape accepted by Ajv");
