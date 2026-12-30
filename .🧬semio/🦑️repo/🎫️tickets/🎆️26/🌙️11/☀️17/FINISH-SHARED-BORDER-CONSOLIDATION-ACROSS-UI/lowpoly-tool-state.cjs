const fs = require("node:fs"), assert = require("node:assert/strict"), Ajv = require("ajv"), ts = require("typescript"), vm = require("node:vm"), pathApi = require("node:path");
const fixture = require("./lowpoly-tool-state.json");
for (const path of fixture.schemas) {
  const schema = JSON.parse(fs.readFileSync(path, "utf8"));
  assert.equal(schema.properties[fixture.forbiddenProperty], undefined, path);
  assert.ok(!schema.required.includes(fixture.forbiddenProperty), path);
  const value = Object.fromEntries(schema.required.map(key => {
    const field = schema.properties[key];
    if (!("default" in field)) throw new Error(`Missing fixture default ${key}`);
    return [key, field.default];
  }));
  const validate = new Ajv({strict:false}).compile(schema);
  assert.equal(validate(value), true, JSON.stringify(validate.errors));
  assert.equal(validate({...value, [fixture.forbiddenProperty]: "fill"}), false, path);
  const source = fs.readFileSync(pathApi.join(pathApi.dirname(path), "🟦️.ts"), "utf8");
  const compiled = ts.transpileModule(source, {compilerOptions: {module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022}}).outputText;
  const context = {exports:{}};
  vm.runInNewContext(compiled, context);
  const parse = context.exports["parse" + schema.title];
  assert.deepEqual(JSON.parse(JSON.stringify(parse(value))), value);
  assert.throws(() => parse({...value, [fixture.forbiddenProperty]: "fill"}));
}
console.log(`Ajv validated ${fixture.schemas.length} tool-free state schemas`);

(async()=>{
  const {parse}=await import("graphql");
  const protobuf=require("protobufjs");
  for(const path of fixture.schemas){
    const schema=JSON.parse(fs.readFileSync(path,"utf8"));
    const directory=pathApi.dirname(path);
    const graph=parse(fs.readFileSync(pathApi.join(directory,"🔗️.graphql"),"utf8"));
    const graphType=graph.definitions.find(item=>item.kind==="ObjectTypeDefinition"&&item.name.value===schema.title);
    const proto=protobuf.parse(fs.readFileSync(pathApi.join(directory,"🛰️.proto"),"utf8")).root.lookupType("semio.app.lowpoly.lowpoly."+schema.title);
    const expected=Object.keys(schema.properties).sort();
    assert.deepEqual(graphType.fields.map(field=>field.name.value).sort(),expected);
    assert.deepEqual(Object.keys(proto.fields).sort(),expected);
  }
  console.log("GraphQL and protobuf fields agree with both schemas");
})().catch(error=>{console.error(error);process.exitCode=1;});
