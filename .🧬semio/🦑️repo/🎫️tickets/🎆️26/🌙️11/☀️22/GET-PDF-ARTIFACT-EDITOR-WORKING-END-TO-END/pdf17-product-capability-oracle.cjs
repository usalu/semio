const fs = require("node:fs");
const path = require("node:path");
const Ajv = require("ajv");
const candidate = require("./pdf17-product-capability-candidate.json");
const catalog = name => JSON.parse(fs.readFileSync(path.join(process.cwd(), "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts", name, "📜️artifact-definition.json"), "utf8"));
const [pdf, binary, deflate] = ["📖️pdf", "💾️binary", "🗜️deflate"].map(catalog);
const string = {type:"string", minLength:1};
const strings = {type:"array", minItems:1, uniqueItems:true, items:string};
const properties = Object.fromEntries(["status","product","artifact","documentSchema","semanticSchema","standard","profile","sourceDialect","representation","codec","factory","deflateFactory","unscopedMutations"].map(key => [key,string]));
Object.assign(properties, {runtimeCapabilities:strings,foreignDependencies:strings,observedResourceKinds:strings,resourceKindsExhaustive:{const:false},statusGates:strings,binaryFactory:{type:"null"}});
const validate = new Ajv({allErrors:true}).compile({type:"object",additionalProperties:false,required:Object.keys(properties),properties});
function oracle(value) {
  const errors = [];
  if (!validate(value)) return ["shape"];
  const one = (items,id) => items.filter(item => item.id === id);
  const demand = (yes,message) => {if (!yes) errors.push(message)};
  demand(value.status === "candidate-not-a-production-descriptor", "candidate status");
  demand(pdf.id === value.artifact, "artifact");
  const standard=one(pdf.standards,value.standard), profile=one(pdf.profiles,value.profile), dialect=one(pdf.source_dialects,value.sourceDialect), rep=one(pdf.representations,value.representation), codec=one(pdf.codecs,value.codec);
  demand(standard.length===1 && profile.length===1 && dialect.length===1 && rep.length===1 && codec.length===1, "catalog identities");
  if (profile.length && dialect.length && rep.length) demand([profile[0],dialect[0],rep[0]].every(item=>item.standard===value.standard), "standard closure");
  if (codec.length) {
    const c=codec[0], b=c.native_factory;
    demand(c.executable_registration===true && b?.factory_id===value.factory && b?.artifact_schema===value.documentSchema, "factory binding");
    demand(c.from===value.sourceDialect && c.to===value.sourceDialect && value.runtimeCapabilities.includes(b?.runtime_capability_id), "codec capability closure");
  }
  const selected=value.runtimeCapabilities.map(id=>one(pdf.runtime_capabilities,id));
  demand(selected.every(entries=>entries.length===1), "runtime capability identity");
  const has=(category,namespace,claim)=>selected.flat().some(item=>item.category===category && item.claims?.some(entry=>entry.namespace===namespace && entry.value===claim));
  demand(has("schema","schema",value.semanticSchema), "semantic schema claim");
  demand(has("representation","mime","application/pdf") && has("representation","extension",".pdf"), "representation claims");
  demand(has("composer","dialect","s.stdio.pdf@1.7/*"), "base composer claim");
  demand(JSON.stringify([...value.foreignDependencies].sort())===JSON.stringify([...pdf.dependencies].sort()), "foreign catalog dependencies");
  demand(binary.id==="s.stdio.binary" && binary.codecs.length===0 && value.binaryFactory===null, "binary factory semantics");
  demand(deflate.id==="s.stdio.deflate" && deflate.dependencies.includes(binary.id) && deflate.codecs.some(item=>item.executable_registration && item.native_factory?.factory_id===value.deflateFactory), "deflate factory binding");
  return errors;
}
const good = oracle(candidate);
if (good.length) throw Error("candidate mismatch: "+good.join(", "));
for (const [name,mutate] of [["missing codec capability",x=>x.runtimeCapabilities=x.runtimeCapabilities.filter(id=>!id.includes("codec-stdio-pdf-1-7"))],["wrong native factory",x=>x.factory="missing"],["missing foreign dependency",x=>x.foreignDependencies=x.foreignDependencies.filter(id=>id!=="s.stdio.binary")],["duplicate runtime capability",x=>x.runtimeCapabilities.push(x.runtimeCapabilities[0])]]) {
  const changed=structuredClone(candidate); mutate(changed);
  if (!oracle(changed).length) throw Error("oracle accepted "+name);
}
console.log("candidate catalog identities, claims, factory bindings and four negative cases pass; runtime closure is not proved");
