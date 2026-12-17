import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { semioSchemaAjvV1 } from '@semio-tech/framework/schema/oracles/validator';
import { frameworkSourcePath } from '@semio-tech/framework/test/source-text';
const root='✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any';
const read=(p:string)=>JSON.parse(readFileSync(p,'utf8'));
const schema=join(root,'🧬️schema');const agg=read(join(schema,'🧬️mutations/🔣️.json')),snap=read(join(schema,'📸️snapshot/🔣️.json')),diff=read(join(schema,'🔺️diff/🔣️.json'));
const ajv=semioSchemaAjvV1({strict:true,allErrors:true});const docs=[snap,diff,read(join(schema,'🔣️.json')),agg];
for(const x of readdirSync(join(schema,'🧬️mutations'),{withFileTypes:true}))if(x.isDirectory()&&existsSync(join(schema,'🧬️mutations',x.name,'🧬️schema/🔣️.json')))docs.push(read(join(schema,'🧬️mutations',x.name,'🧬️schema/🔣️.json')));
const scopes=Object.values(read(frameworkSourcePath('🛍️products/🦑️repo/🔨️modules/📚️library/🔣️schema-catalog.json')).scopes) as any[];
const ids=new Map(docs.filter(x=>x.$id).map(x=>[x.$id,x]));
for(let more=true;more;){more=false;for(const doc of [...ids.values()])for(const x of JSON.stringify(doc).matchAll(/"\$ref":"(https:[^"#]+)/g)){if(ids.has(x[1]))continue;const scope=scopes.find(y=>{const f=join(y.path,y.formats['🔣️jsonschema']??'');return f.endsWith('.json')&&existsSync(f)&&read(f).$id===x[1]});if(!scope)throw Error(x[1]);const found=read(join(scope.path,scope.formats['🔣️jsonschema']));ids.set(found.$id,found);more=true}}
for(const doc of ids.values())ajv.addSchema(doc);
const b=join(root,'🧪️tests/🧫️fixtures/🧬️mutations/☀️update-renewables/✅apply');for(const [file,doc] of [['🔣️.before.json',snap],['🔣️.mutation.json',agg],['🔣️.diff.json',diff]] as const){const v=ajv.getSchema(doc.$id)!;const ok=v(read(join(b,file)));console.log(file,ok,JSON.stringify(v.errors));}

function walk(d:string):string[]{return readdirSync(d,{withFileTypes:true}).flatMap(e=>e.isDirectory()?walk(join(d,e.name)):/🔣️\.(before|after)\.json$/.test(e.name)?[join(d,e.name)]:[])}
const counts:Record<string,number>={};for(const f of walk(join(root,'🧪️tests/🧫️fixtures/🧬️mutations'))){const v=ajv.getSchema(snap.$id)!;if(!v(read(f)))for(const e of v.errors??[]){const key=e.instancePath+' '+e.keyword+' '+JSON.stringify(e.params);counts[key]=(counts[key]??0)+1}}console.log('snapshot errors',JSON.stringify(counts));

type Schema = Record<string, any>; type Json = null | boolean | number | string | Json[] | {[key:string]:Json};
const pythonFloat = (value: number): string => {
  if (!Number.isFinite(value)) throw new Error(`${value} has no JSON spelling`);
  if (value === 0) return Object.is(value, -0) ? "-0.0" : "0.0";
  const [mantissa, power] = value.toExponential().split("e") as [string, string];
  const exponent = Number(power);
  const digits = mantissa.replace("-", "").replace(".", "");
  const sign = value < 0 ? "-" : "";
  if (exponent < -4 || exponent >= 16) return `${sign}${digits[0]}${digits.length > 1 ? `.${digits.slice(1)}` : ""}e${exponent < 0 ? "-" : "+"}${String(Math.abs(exponent)).padStart(2, "0")}`;
  if (exponent < 0) return `${sign}0.${"0".repeat(-exponent - 1)}${digits}`;
  const whole = digits.slice(0, exponent + 1).padEnd(exponent + 1, "0");
  return `${sign}${whole}.${digits.slice(exponent + 1) || "0"}`;
};

/** 🧭️ Resolves `$ref`s across every loaded schema document by `$id` and local pointer. */
class Schemas {
  readonly byId = new Map<string, Schema>();
  add(schema: Schema): void {
    if (typeof schema.$id === "string") this.byId.set(schema.$id, schema);
  }
  resolve(node: Schema, base: Schema): { node: Schema; base: Schema } {
    let current = { node, base };
    while (typeof current.node.$ref === "string") {
      const [id, pointer] = (current.node.$ref as string).split("#") as [string, string | undefined];
      const document = id === "" ? current.base : this.byId.get(id);
      if (!document) throw new Error(`unresolved ${current.node.$ref}`);
      const target = (pointer ?? "").split("/").slice(1).reduce<Schema>((position, key) => position?.[key], document);
      if (!target) throw new Error(`unresolved ${current.node.$ref}`);
      current = { node: target, base: document };
    }
    return current;
  }
}

const kindOf = (value: Json): string => (value === null ? "null" : Array.isArray(value) ? "array" : typeof value === "number" ? "number" : typeof value);
const admits = (node: Schema, value: Json): boolean => {
  if (node.const !== undefined) return node.const === value;
  if (Array.isArray(node.enum)) return node.enum.includes(value);
  const types: string[] = Array.isArray(node.type) ? node.type : node.type ? [node.type] : [];
  const kind = kindOf(value);
  return types.length === 0 || types.some((type) => type === kind || (type === "integer" && kind === "number"));
};

/** ✍️️ The committed text of `value` at schema position `node`: `json.dumps(indent=2, ensure_ascii=False)` plus a newline. */
const encode = (schemas: Schemas, value: Json, node: Schema, base: Schema, indent = ""): string => {
  const resolved = schemas.resolve(node, base);
  const { node: position, base: owner } = resolved;
  const branches = (position.oneOf ?? position.anyOf) as Schema[] | undefined;
  if (branches) {
    const choices = branches.map((branch) => schemas.resolve(branch, owner));
    const tagged = value !== null && typeof value === "object" && !Array.isArray(value);
    const chosen =
      choices.find(({ node: branch }) => value === null && (branch.type === "null" || (Array.isArray(branch.type) && branch.type.includes("null")))) ??
      choices.find(({ node: branch }) => tagged && branch.properties && Object.keys(branch.properties).some((key) => branch.properties[key].const !== undefined && branch.properties[key].const === (value as Record<string, Json>)[key])) ??
      choices.find(({ node: branch }) => tagged && branch.required?.length === 1 && Object.keys(value as object).length === 1 && Object.hasOwn(value as object, branch.required[0])) ??
      choices.find(({ node: branch }) => admits(branch, value) && (!tagged || !branch.properties || Object.keys(value as object).every((key) => Object.hasOwn(branch.properties, key))));
    if (!chosen) throw new Error(`no branch admits ${JSON.stringify(value).slice(0, 80)}`);
    return encode(schemas, value, chosen.node, chosen.base, indent);
  }
  if (value === null || typeof value === "boolean" || typeof value === "string") return JSON.stringify(value);
  if (typeof value === "number") {
    const types: string[] = Array.isArray(position.type) ? position.type : position.type ? [position.type] : [];
    return types.includes("integer") || (!types.includes("number") && Number.isInteger(value)) ? String(value) : pythonFloat(value);
  }
  const inner = `${indent}  `;
  if (Array.isArray(value)) return value.length === 0 ? "[]" : `[\n${value.map((item) => inner + encode(schemas, item, position.items ?? {}, owner, inner)).join(",\n")}\n${indent}]`;
  const entries = Object.entries(value);
  if (entries.length === 0) return "{}";
  const member = (key: string): Schema => position.properties?.[key] ?? (typeof position.additionalProperties === "object" ? position.additionalProperties : {});
  return `{\n${entries.map(([key, item]) => `${inner}${JSON.stringify(key)}: ${encode(schemas, item, member(key), owner, inner)}`).join(",\n")}\n${indent}}`;
};

const maps=new Schemas();for(const d of ids.values())maps.add(d);
const twinMutation=(await import(join(process.cwd(),schema,'🧬️mutations/🟦️.ts'))).parseDin18599Mutation;
const twinDiff=(await import(join(process.cwd(),schema,'🔺️diff/🟦️.ts'))).parseDin18599Diff;
for(const [f,d,parser] of [['🔣️.mutation.json',agg,twinMutation],['🔣️.diff.json',diff,twinDiff]] as const){const text=readFileSync(join(b,f),'utf8'),parsed=parser(JSON.parse(text)),actual=encode(maps,parsed,d,d)+'\n';let i=0;while(i<text.length&&text[i]===actual[i])i++;console.log('canonical',f,'first difference',i,JSON.stringify(text.slice(i,i+100)),JSON.stringify(actual.slice(i,i+100)),'semantic same',JSON.stringify(parsed)===JSON.stringify(JSON.parse(text)));}

const twinSnap=(await import(join(process.cwd(),schema,'📸️snapshot/🟦️.ts'))).parseDin18599Snapshot;
function all(d:string):string[]{return readdirSync(d,{withFileTypes:true}).flatMap(e=>e.isDirectory()?all(join(d,e.name)):/🔣️\.(mutation|before|after|diff)\.json$/.test(e.name)?[join(d,e.name)]:[])}
const stat:Record<string,number>={};function delta(a:any,b:any,path=''){if(a&&b&&typeof a==='object'&&typeof b==='object'){for(const k of Object.keys(b))if(!(k in a)){const x=path+'/'+k;stat['added '+x]=(stat['added '+x]??0)+1}else delta(a[k],b[k],path+'/'+k);for(const k of Object.keys(a))if(!(k in b)){const x=path+'/'+k;stat['removed '+x]=(stat['removed '+x]??0)+1}}else if(a!==b){stat['value '+path]=(stat['value '+path]??0)+1}}
for(const f of all(join(root,'🧪️tests/🧫️fixtures/🧬️mutations'))){const role=f.includes('.mutation.json')?'mutation':f.includes('.diff.json')?'diff':'snapshot';const d=role==='mutation'?agg:role==='diff'?diff:snap;const parser=role==='mutation'?twinMutation:role==='diff'?twinDiff:twinSnap;let value=read(f);if(role==='snapshot'&&!('thermalBridgeCorrection' in value))value.thermalBridgeCorrection=null;const validate=ajv.getSchema(d.$id)!;if(!validate(value)){stat['refused '+role]=(stat['refused '+role]??0)+1;continue}try{const parsed=parser(value);delta(value,parsed,role);if(encode(maps,parsed,d,d)+'\n'!==readFileSync(f,'utf8'))stat['canonical '+role]=(stat['canonical '+role]??0)+1}catch(e){stat['twin error '+role]=(stat['twin error '+role]??0)+1}}console.log('all-role findings',JSON.stringify(stat));

for(const f of all(join(root,'🧪️tests/🧫️fixtures/🧬️mutations')).filter(f=>f.includes('.diff.json'))){const v=ajv.getSchema(diff.$id)!;if(!v(read(f)))console.log('invalid diff',f,JSON.stringify(v.errors));}

const {createHash}=await import('node:crypto');const {mkdirSync,writeFileSync}=await import('node:fs');const generated='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/NORM-ARTIFACTS-FEATURE-COMPLETE-COMPLIANCE-ASSESSMENTS/🗑️generated';mkdirSync(generated,{recursive:true});
const candidates=[];let negatives=0;for(const f of all(join(root,'🧪️tests/🧫️fixtures/🧬️mutations'))){const role=f.includes('.mutation.json')?'mutation':f.includes('.diff.json')?'diff':'snapshot';const d=role==='mutation'?agg:role==='diff'?diff:snap;const parser=role==='mutation'?twinMutation:role==='diff'?twinDiff:twinSnap;const text=readFileSync(f,'utf8');let value=JSON.parse(text);if(role==='snapshot'&&!('thermalBridgeCorrection' in value))value.thermalBridgeCorrection=null;if(role==='diff')for(const row of value.zones?.modified??[])if(!('fanSchedule' in row.patch))row.patch.fanSchedule=null;const validate=ajv.getSchema(d.$id)!;if(!validate(value)){const outcome=join(f.slice(0,f.lastIndexOf('/')),'🔣️.outcome.json');if(role==='mutation'&&existsSync(outcome)&&read(outcome).code==='mutation.invariant'){negatives++;continue}throw Error('unexpected rejection '+f+' '+JSON.stringify(validate.errors))}const parsed=parser(value),encoded=encode(maps,parsed,d,d)+'\n';if(!validate(JSON.parse(encoded)))throw Error('invalid candidate '+f);if(encoded!==text)candidates.push({path:f,role,sha256:createHash('sha256').update(text).digest('hex'),text:encoded});}writeFileSync(join(generated,'din18599-candidates.json'),JSON.stringify(candidates));console.log('staged',candidates.length,'negative mutations skipped',negatives);
