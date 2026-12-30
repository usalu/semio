const fs=require("node:fs"),path=require("node:path"),ts=require("typescript"),Ajv=require("ajv");
const dir=__dirname,fixture=JSON.parse(fs.readFileSync(path.join(dir,"backend-optimizer-cases.json"),"utf8"));
const schema={type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",minItems:4,items:{type:"object",required:["name","environment","ambient","skip"],additionalProperties:false,properties:{name:{type:"string"},environment:{type:["string","null"]},ambient:{type:"string"},skip:{type:"boolean"}}}}}};
if(!new Ajv({strict:false}).validate(schema,fixture))throw Error("invalid neutral fixture");
const file="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts";
const tree=ts.createSourceFile(file,fs.readFileSync(path.join(process.cwd(),file),"utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
const fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="optimizeComponentCoresV1");
const guard=fn?.body?.statements.find(node=>ts.isIfStatement(node)&&node.expression.getText(tree).includes("SEMIO_WASM_OPT"));
if(!guard)throw Error("actual optimization guard not found");
const evaluate=new Function("work","process","COMPONENT_PROFILE_POLICIES","return "+guard.expression.getText(tree));
for(const row of fixture.cases){const work={deliverable:{profile:"release"},...(row.environment===null?{}:{environment:{SEMIO_WASM_OPT:row.environment}})};let actual;try{actual=evaluate(work,{env:{SEMIO_WASM_OPT:row.ambient}},{release:{shipped:true}})}catch(error){throw Error(row.name+": "+error.message)}if(actual!==row.skip)throw Error(row.name+": wrong result");}
console.log("PASS: "+fixture.cases.length+" neutral optimizer environment cases; fixture validated by AJV");
