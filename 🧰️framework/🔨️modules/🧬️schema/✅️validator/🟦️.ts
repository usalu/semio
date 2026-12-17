import type {SchemaReferenceRequest,SchemaReferenceControl} from "../📄️source/🔗️closure/🟦️.ts";
/** 🧩️ Describes a non-null, non-array object whose member values are unknown. */
export type UnknownRecord = Record<string, unknown>;

/** 🛡️ Admits non-null objects without cloning or requiring plain JSON identity. */
export function requireRecord(value: unknown, name: string): UnknownRecord {
  if (typeof value !== "object" || value === null || Array.isArray(value)) throw new Error(`${name} must be an object`);
  return value as UnknownRecord;
}

/** 🧵️ Preserves string-array identity and the language's occupied-slot semantics. */
export function requireStringArray(value: unknown, name: string): readonly string[] {
  if (!Array.isArray(value) || value.some(item => typeof item !== "string")) throw new Error(`${name} must be a string array`);
  return value;
}

/** 📝️ Requires a non-empty string without trimming or changing its spelling. */
export function requireString(value: unknown, name: string): string {
  if (typeof value !== "string" || value.length === 0) throw new Error(`${name} must be a non-empty string`);
  return value;
}

/** 🔒️ Narrows an unchanged string to an explicitly admitted literal. */
export function requireLiteral<T extends string>(value: unknown, name: string, allowed: readonly T[]): T {
  const text = requireString(value, name);
  if (!allowed.includes(text as T)) throw new Error(`${name} must be one of ${allowed.join(", ")}`);
  return text as T;
}

/** 🔑️ Requires exactly the declared enumerable own keys without changing either input. */
export function requireExactKeys(value: UnknownRecord, keys: readonly string[], name: string): void {
  const actual = Object.keys(value).sort(), expected = [...keys].sort();
  if (actual.length !== expected.length || actual.some((key, index) => key !== expected[index])) throw new Error(`${name} must contain exactly ${expected.join(", ")}`);
}

/** 🔐️ Compiles only a detached immutable expected-key image, reenumerating each actual object. */
export function compileExactKeysV1(keys: readonly string[]): (value: UnknownRecord, name: string) => void {
  const expected = Object.freeze([...keys].sort()), membership = new Set(expected);
  return (value, name) => {
    const actual = Object.keys(value);
    if (actual.length === expected.length) {
      let valid = true;
      for (const key of actual) if (!membership.has(key)) { valid = false; break; }
      if (valid) return;
    }
    throw new Error(`${name} must contain exactly ${expected.join(", ")}`);
  };
}

//#region 🔣️JsonSchemaSubset
function jsonSchemaSubsetObject(value: unknown): Record<string, unknown> | undefined {
  return typeof value === "object" && value !== null && !Array.isArray(value) ? value as Record<string, unknown> : undefined;
}


/** ⚖️ Compares JSON values with ordered arrays and unordered object members. */
export function jsonSchemaSubsetValueEquals(left: unknown, right: unknown): boolean {
  if (left === right) return true;
  if (typeof left !== "object" || left === null || typeof right !== "object" || right === null || Array.isArray(left) !== Array.isArray(right)) return false;
  if (Array.isArray(left)) return left.length === (right as unknown[]).length && left.every((member, index) => jsonSchemaSubsetValueEquals(member, (right as unknown[])[index]));
  const a = left as Record<string, unknown>, b = right as Record<string, unknown>, keys = Object.keys(a);
  return keys.length === Object.keys(b).length && keys.every(key => Object.hasOwn(b, key) && jsonSchemaSubsetValueEquals(a[key], b[key]));
}


function jsonSchemaSubsetValueKey(value: unknown): string {
  if (Array.isArray(value)) return `[${value.map(jsonSchemaSubsetValueKey).join(",")}]`;
  if (value !== null && typeof value === "object") return `{${Object.keys(value).sort().map(key => `${JSON.stringify(key)}:${jsonSchemaSubsetValueKey(Reflect.get(value, key))}`).join(",")}}`;
  return `${typeof value}:${JSON.stringify(value)}`;
}
function jsonSchemaSubsetDuplicates(values: readonly unknown[]): boolean {
  const buckets = new Map<string, unknown[]>();
  for (const value of values) {
    const key = jsonSchemaSubsetValueKey(value), bucket = buckets.get(key);
    if (bucket?.some(previous => jsonSchemaSubsetValueEquals(previous, value))) return true;
    if (bucket) bucket.push(value); else buckets.set(key, [value]);
  }
  return false;
}

function jsonSchemaSubsetTypeMatches(type: unknown, value: unknown): boolean {
  if (Array.isArray(type)) return type.some((candidate) => jsonSchemaSubsetTypeMatches(candidate, value));
  if (type === "object") return jsonSchemaSubsetObject(value) !== undefined;
  if (type === "array") return Array.isArray(value);
  if (type === "string") return typeof value === "string";
  if (type === "integer") return typeof value === "number" && Number.isInteger(value);
  if (type === "number") return typeof value === "number" && Number.isFinite(value);
  if (type === "boolean") return typeof value === "boolean";
  if (type === "null") return value === null;
  return true;
}

/** 🔤️ Counts Unicode characters from UTF16 without constructing an iterator or character array. */
function jsonSchemaSubsetStringLength(value: string): number {
  let length = value.length;
  for (let index = 0; index + 1 < value.length; index++) {
    const high = value.charCodeAt(index);
    if (high >= 0xd800 && high <= 0xdbff) {
      const low = value.charCodeAt(index + 1);
      if (low >= 0xdc00 && low <= 0xdfff) { length--; index++; }
    }
  }
  return length;
}


/** 🧭️ Resolution context: the document a local `#/…` pointer walks, plus every sibling document a cross-document `$ref` names by `$id`. */
interface JsonSchemaSubsetScope { readonly root: unknown; readonly originalRoot: unknown; readonly documents: ReadonlyMap<string, unknown>; readonly references?: ReadonlyMap<unknown,unknown> }

interface SchemaUriReference { readonly scheme?:string; readonly authority?:string; readonly path:string; readonly query?:string }
function schemaUriReference(value:string):SchemaUriReference {
 const source=value.split('#',1)[0]!,question=source.indexOf('?'),hierarchy=question<0?source:source.slice(0,question),query=question<0?undefined:source.slice(question+1),colon=hierarchy.indexOf(':');
 const scheme=colon>0&&/^[A-Za-z][A-Za-z0-9+.-]*$/.test(hierarchy.slice(0,colon))?hierarchy.slice(0,colon):undefined,rest=scheme===undefined?hierarchy:hierarchy.slice(colon+1);
 if(!rest.startsWith('//'))return{scheme,path:rest,query};
 const slash=rest.indexOf('/',2);return{scheme,authority:slash<0?rest.slice(2):rest.slice(2,slash),path:slash<0?'':rest.slice(slash),query};
}
function schemaUriPathWithoutDots(path:string):string {
 let output='';
 while(path.length){
  if(path.startsWith('../'))path=path.slice(3);
  else if(path.startsWith('./'))path=path.slice(2);
  else if(path.startsWith('/./'))path=path.slice(2);
  else if(path==='/.')path='/';
  else if(path.startsWith('/../')||path==='/..'){path=path==='/..'?'/':path.slice(3);output=output.slice(0,Math.max(0,output.lastIndexOf('/')));}
  else if(path==='.'||path==='..')path='';
  else{const slash=path.indexOf('/',path.startsWith('/')?1:0),end=slash<0?path.length:slash;output+=path.slice(0,end);path=path.slice(end);}
 }
 return output;
}
/** 🧭️ Resolves a document URI against its declared base using the same generic contract as Rust.
 * @see https://www.rfc-editor.org/rfc/rfc3986#section-5.2 */
export function resolveSchemaDocumentReference(value:string,base?:string):string {
 const reference=schemaUriReference(value),parent=schemaUriReference(base??''),scheme=reference.scheme??parent.scheme,authority=reference.scheme!==undefined?reference.authority:reference.authority??parent.authority;
 let path:string,query:string|undefined;
 if(reference.scheme!==undefined||reference.authority!==undefined){path=schemaUriPathWithoutDots(reference.path);query=reference.query;}
 else if(reference.path===''){path=schemaUriPathWithoutDots(parent.path);query=reference.query??parent.query;}
 else if(reference.path.startsWith('/')){path=schemaUriPathWithoutDots(reference.path);query=reference.query;}
 else{const prefix=parent.authority!==undefined&&parent.path===''?'/':parent.path.slice(0,parent.path.lastIndexOf('/')+1);path=schemaUriPathWithoutDots(prefix+reference.path);query=reference.query;}
 return(scheme===undefined?'':scheme+':')+(authority===undefined?'':'//'+authority)+path+(query===undefined?'':'?'+query);
}

/** 🔗️ Resolves registered documents and UTF8 JSON Pointer fragments while retaining the original root. */
function jsonSchemaSubsetResolve(scope: JsonSchemaSubsetScope, reference: string): JsonSchemaSubsetScope & { readonly target: unknown } | undefined {
 const hash=reference.indexOf('#'),document=hash<0?reference:reference.slice(0,hash),fragment=decodeURIComponent(hash<0?'':reference.slice(hash+1)),id=resolveSchemaDocumentReference(document,typeof jsonSchemaSubsetObject(scope.root)?.$id==='string'?jsonSchemaSubsetObject(scope.root)!.$id as string:undefined);
 const currentId=jsonSchemaSubsetObject(scope.root)?.$id,originalId=jsonSchemaSubsetObject(scope.originalRoot)?.$id;
 const root=document===''||(typeof currentId==='string'&&resolveSchemaDocumentReference(currentId)===id)?scope.root:typeof originalId==='string'&&resolveSchemaDocumentReference(originalId)===id?scope.originalRoot:scope.documents.get(id);
 if(root===undefined||(fragment!==''&&!fragment.startsWith('/')))return undefined;
 let target:unknown=root;
 if(fragment!=='')for(const segment of fragment.slice(1).split('/')){const key=segment.replace(/~1/g,'/').replace(/~0/g,'~');target=Array.isArray(target)?(/^(?:0|[1-9][0-9]*)$/.test(key)?target[Number(key)]:undefined):jsonSchemaSubsetObject(target)?.[key];}
 return target===undefined?undefined:{...scope,root,target};
}

/** 📚️ Indexes required unique document identifiers through the shared URI policy. */
function jsonSchemaSubsetDocuments(documents:readonly unknown[]):ReadonlyMap<string,unknown>{
 const indexed=new Map<string,unknown>();
 for(const document of documents){const declared=jsonSchemaSubsetObject(document)?.$id;if(typeof declared!=='string')throw Error('sibling schema document requires an id');const id=resolveSchemaDocumentReference(declared);if(indexed.has(id))throw Error('duplicate sibling schema id '+id);indexed.set(id,document);}
 return indexed;
}

function jsonSchemaSubsetSnapshot(value: unknown, copies = new Map<object, unknown>()): unknown {
  if (typeof value !== "object" || value === null) return value;
  const prior = copies.get(value);
  if (prior !== undefined) return prior;
  const result: Record<string, unknown> | unknown[] = Array.isArray(value) ? new Array(value.length) : Object.create(null);
  copies.set(value, result);
  for (const key of Object.keys(value)) Reflect.set(result, key, jsonSchemaSubsetSnapshot(Reflect.get(value, key), copies));
  return result;
}

type JsonSchemaSubsetCheck = (value: unknown, path: string) => string[];

/** 🏎️ Schema patterns whose three look-aheads each scan the whole path again, with the regular expression that accepts exactly the same strings in one pass (the verdicts are checked against the original on every distinct pattern of the repository's schemas and against Ajv in the validator tests). */
const jsonSchemaSubsetLinearPatterns: ReadonlyMap<string, string> = new Map([[String.raw`^(?!/)(?!.*(?:^|/)\.\.(?:/|$))(?!.*\\)(?!.*\u0000).+$`, String.raw`^(?=[^\n\r\u2028\u2029])(?!/)(?:(?!\.\.(?:/|$))[^/\\\u0000\n\r\u2028\u2029]*(?:/|$))+$`]]);

/** 🧬️ Compiles one schema pattern in unicode mode, through its single-pass equivalent when one is known. */
function jsonSchemaSubsetPattern(source: string): RegExp { return new RegExp(jsonSchemaSubsetLinearPatterns.get(source) ?? source, "u"); }

/** 🧱️ An explicitly prepared snapshot owns reusable schema decisions and observes each supplied value anew. */
export interface CompiledJsonSchemaSubset { validate(value: unknown): string[] }

/** ⚡️ Compiles references, regexes and property tables once without retaining mutable caller schema aliases. */
export function compileJsonSchemaSubset(schema: unknown, root: unknown = schema, documents: readonly unknown[] = []): CompiledJsonSchemaSubset {
 const snapshot=jsonSchemaSubsetSnapshot({schema,root,documents}) as {schema:unknown;root:unknown;documents:readonly unknown[]};
 return compileJsonSchemaSubsetSnapshot(snapshot.schema,{root:snapshot.root,originalRoot:snapshot.root,documents:jsonSchemaSubsetDocuments(snapshot.documents)});
}

/** 📍️ Compiles captured documents through the normative Source closure, retaining physical retrieval and declared resource identities. */
export async function compileJsonSchemaSourceSubset(request:SchemaReferenceRequest,control:SchemaReferenceControl):Promise<CompiledJsonSchemaSubset>{
 const dialect=Object.getOwnPropertyDescriptor(request,"dialect")?.value,closure=await(await import("../📄️source/🔗️closure/🟦️.ts")).schemaReferenceClosure(request,control);if(dialect!=="draft-07")throw Error("The owned schema subset requires draft-07");
 const documents=new Map([closure.root,...closure.documents].map(input=>[input.id,JSON.parse(input.source) as unknown])),references=new Map<unknown,unknown>();
 const at=(id:string,pointer:string):unknown=>{let node=documents.get(id);if(pointer!=="")for(const part of pointer.slice(1).split("/"))node=(node as Record<string,unknown>)[part.replace(/~1/g,"/").replace(/~0/g,"~")];return node;};
 for(const edge of closure.edges){if(!documents.has(edge.origin.id))continue;references.set(at(edge.origin.id,edge.origin.pointer.slice(0,-"/$ref".length)),at(edge.target.id,edge.target.pointer));}
 const root=documents.get(closure.root.id);return compileJsonSchemaSubsetSnapshot(root,{root,originalRoot:root,documents:new Map(),references});
}

/** 🧱️ Builds the shared immutable validation plans from one owned schema graph. */
function compileJsonSchemaSubsetSnapshot(schema:unknown,scope:JsonSchemaSubsetScope):CompiledJsonSchemaSubset{
  const plans = new Map<unknown, Map<unknown, JsonSchemaSubsetCheck>>();
  const prepare = (schema: unknown, scope: JsonSchemaSubsetScope): JsonSchemaSubsetCheck => {
    const contract = jsonSchemaSubsetObject(schema);
    if (!contract) {
      if (schema === true) return () => [];
      if (schema === false) return (_value, path) => [`${path} is refused by its false schema`];
      throw new Error("Schema object or boolean required");
    }
    let scoped = plans.get(scope.root);
    if (!scoped) { scoped = new Map(); plans.set(scope.root, scoped); }
    const prior = scoped.get(contract);
    if (prior) return prior;
    let ready: JsonSchemaSubsetCheck;
    const check: JsonSchemaSubsetCheck = (value, path) => ready(value, path);
    scoped.set(contract, check);
    const resolved = typeof contract.$ref === "string" ? (scope.references?(scope.references.has(contract)?{...scope,target:scope.references.get(contract)}:undefined):jsonSchemaSubsetResolve(scope,contract.$ref)) : undefined;
    if (typeof contract.$ref === "string" && !resolved) throw new Error("Unresolvable schema reference " + contract.$ref);
    const reference = resolved ? prepare(resolved.target, resolved) : undefined;
    const all = Array.isArray(contract.allOf) ? contract.allOf.map(member => prepare(member, scope)) : [];
    const any = Array.isArray(contract.anyOf) ? contract.anyOf.map(member => prepare(member, scope)) : undefined;
    const one = Array.isArray(contract.oneOf) ? contract.oneOf.map(member => prepare(member, scope)) : undefined;
    const excluded = "not" in contract ? prepare(contract.not, scope) : undefined;
    const condition = "if" in contract ? prepare(contract.if, scope) : undefined;
    const consequent = "then" in contract ? prepare(contract.then, scope) : undefined;
    const alternative = "else" in contract ? prepare(contract.else, scope) : undefined;
    const enums = Array.isArray(contract.enum) ? contract.enum : undefined;
    const pattern = typeof contract.pattern === "string" ? jsonSchemaSubsetPattern(contract.pattern) : undefined;
    const minimumLength = typeof contract.minLength === "number" ? contract.minLength : undefined;
    const maximumLength = typeof contract.maxLength === "number" ? contract.maxLength : undefined;
    const tuple = Array.isArray(contract.items) ? contract.items.map(member => prepare(member, scope)) : undefined;
    const items = tuple === undefined && "items" in contract ? prepare(contract.items, scope) : undefined;
    const additionalItems = tuple !== undefined && "additionalItems" in contract ? prepare(contract.additionalItems, scope) : undefined;
    const contains = "contains" in contract ? prepare(contract.contains, scope) : undefined;
    const required = Array.isArray(contract.required) ? contract.required.filter((key): key is string => typeof key === "string") : [];
    const dependencies = Object.entries(jsonSchemaSubsetObject(contract.dependencies) ?? {}).map(([key, value]) => [key, Array.isArray(value) ? value.filter((name): name is string => typeof name === "string") : prepare(value, scope)] as const);
    const properties = jsonSchemaSubsetObject(contract.properties) ?? {};
    const entries = Object.entries(properties).map(([key, child]) => [key, prepare(child, scope)] as const);
    const patterns = Object.entries(jsonSchemaSubsetObject(contract.patternProperties) ?? {}).map(([pattern, child]) => [new RegExp(pattern, "u"), prepare(child, scope)] as const);
    const names = "propertyNames" in contract ? prepare(contract.propertyNames, scope) : undefined;
    const additional = jsonSchemaSubsetObject(contract.additionalProperties) ? prepare(contract.additionalProperties, scope) : undefined;
    ready = (value, path) => {
      const errors: string[] = [];
      if (reference) errors.push(...reference(value, path));
      if ("const" in contract && !jsonSchemaSubsetValueEquals(value, contract.const)) errors.push(`${path} must equal its const`);
      if (enums && !enums.some(candidate => jsonSchemaSubsetValueEquals(value, candidate))) errors.push(`${path} must be an allowed enum value`);
      for (const member of all) errors.push(...member(value, path));
      if (any && !any.some(member => member(value, path).length === 0)) errors.push(`${path} must match one anyOf branch`);
      if (one) {
        const failures = one.map(member => member(value, path)), matched = failures.filter(branch => branch.length === 0).length;
        if (matched !== 1) errors.push(`${path} must match exactly one oneOf branch (${matched} matched${matched ? "" : "; first error per branch: " + failures.map((branch, index) => `#${index} ${branch[0]}`).join(" | ")})`);
      }
      if (excluded && excluded(value, path).length === 0) errors.push(`${path} must not match its not schema`);
      if (condition) {
        const branch = condition(value, path).length === 0 ? consequent : alternative;
        if (branch) errors.push(...branch(value, path));
      }
      if (!jsonSchemaSubsetTypeMatches(contract.type, value)) { errors.push(`${path} must be ${String(contract.type)}`); return errors; }
      if (typeof value === "string") {
        if (minimumLength !== undefined || maximumLength !== undefined) {
          const length = jsonSchemaSubsetStringLength(value);
          if (minimumLength !== undefined && length < minimumLength) errors.push(`${path} must contain at least ${minimumLength} character(s)`);
          if (maximumLength !== undefined && length > maximumLength) errors.push(`${path} must contain at most ${maximumLength} character(s)`);
        }
        if (pattern && !pattern.test(value)) errors.push(`${path} must match ${contract.pattern}`);
      }
      if (typeof value === "number" && typeof contract.minimum === "number" && value < contract.minimum) errors.push(`${path} must be at least ${contract.minimum}`);
      if (typeof value === "number" && typeof contract.maximum === "number" && value > contract.maximum) errors.push(`${path} must be at most ${contract.maximum}`);
      if (typeof value === "number" && typeof contract.exclusiveMinimum === "number" && value <= contract.exclusiveMinimum) errors.push(`${path} must be greater than ${contract.exclusiveMinimum}`);
      if (typeof value === "number" && typeof contract.exclusiveMaximum === "number" && value >= contract.exclusiveMaximum) errors.push(`${path} must be less than ${contract.exclusiveMaximum}`);
      if (Array.isArray(value)) {
        if (typeof contract.minItems === "number" && value.length < contract.minItems) errors.push(`${path} must contain at least ${contract.minItems} item(s)`);
        if (typeof contract.maxItems === "number" && value.length > contract.maxItems) errors.push(`${path} must contain at most ${contract.maxItems} item(s)`);
        if (contract.uniqueItems === true && jsonSchemaSubsetDuplicates(value)) errors.push(`${path} items must be unique`);
        if (tuple) for (let index = 0; index < value.length; index++) {
          const child = tuple[index] ?? additionalItems;
          if (child) errors.push(...child(value[index], `${path}/${index}`));
        }
        else if (items) for (let index = 0; index < value.length; index++) errors.push(...items(value[index], `${path}/${index}`));
        if (contains && !value.some((item, index) => contains(item, `${path}/${index}`).length === 0)) errors.push(`${path} must contain a matching item`);
      }
      const object = jsonSchemaSubsetObject(value);
      if (object) {
        const keys = Object.keys(object), size = keys.length;
        if (typeof contract.minProperties === "number" && size < contract.minProperties) errors.push(`${path} must contain at least ${contract.minProperties} property(s)`);
        if (typeof contract.maxProperties === "number" && size > contract.maxProperties) errors.push(`${path} must contain at most ${contract.maxProperties} property(s)`);
        for (const key of required) if (!Object.hasOwn(object, key)) errors.push(`${path}/${key} is required`);
        for (const [key, dependency] of dependencies) if (Object.hasOwn(object, key)) {
          if (typeof dependency === "function") errors.push(...dependency(value, path));
          else for (const name of dependency) if (!Object.hasOwn(object, name)) errors.push(`${path}/${name} is required by ${key}`);
        }
        for (const [key, child] of entries) if (Object.hasOwn(object, key)) errors.push(...child(object[key], `${path}/${key}`));
        for (const key of keys) {
          if (names) errors.push(...names(key, `${path}/${key} (name)`));
          let matched = false;
          for (const [pattern, child] of patterns) if (pattern.test(key)) { matched = true; errors.push(...child(object[key], `${path}/${key}`)); }
          if (Object.hasOwn(properties, key) || matched) continue;
          if (contract.additionalProperties === false) errors.push(`${path}/${key} is not allowed`);
          else if (additional) errors.push(...additional(object[key], `${path}/${key}`));
        }
      }
      return errors;
    };
    return check;
  };
  const check = prepare(schema, scope);
  return Object.freeze({ validate: (value: unknown) => check(value, "") });
}

/** ✅️ Validates the owned Draft-07 subset from current schema input; prepared callers reuse explicit immutable snapshots. */
export function validateJsonSchemaSubset(schema: unknown, value: unknown, root: unknown = schema, documents: readonly unknown[] = []): string[] {
  return compileJsonSchemaSubset(schema, root, documents).validate(value);
}
