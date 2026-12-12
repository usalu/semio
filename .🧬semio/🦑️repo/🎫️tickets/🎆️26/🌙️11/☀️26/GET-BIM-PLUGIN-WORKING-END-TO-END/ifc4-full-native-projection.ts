import {readFileSync,readdirSync,mkdirSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {deepStrictEqual,strictEqual} from 'node:assert';
import {createHash} from 'node:crypto';
const cut=process.argv[2]!, out=process.argv[3]!, ifc=join(cut,'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc'), extract=join(ifc,'📚️catalog/🛠️extract'), dir=join(ifc,'🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📚️catalog');
const {extractExpressCatalog}=await import(pathToFileURL(join(extract,'🟦️.ts')).href);
const {renderRustCatalog}=await import(pathToFileURL(join(extract,'🦀️render.ts')).href);
const {encodeCatalogPack,decodeCatalogPack}=await import(pathToFileURL(join(extract,'📦️pack.ts')).href);
const text=readFileSync(join(dir,readdirSync(dir).find(n=>n.endsWith('.exp'))!),'utf8'),manifest=JSON.parse(readFileSync(join(dir,'source.json'),'utf8')),meta=JSON.parse(readFileSync(join(dir,'🔣️.json'),'utf8'));
strictEqual(createHash('sha256').update(text).digest('hex'),manifest.source.sha256);
function masked(s:string):string{let out='',i=0,depth=0,quote=false;while(i<s.length){const a=s[i]!,b=s[i+1];if(depth){if(a==='('&&b==='*'){depth++;out+='  ';i+=2}else if(a==='*'&&b===')'){depth--;out+='  ';i+=2}else{out+=a==='\n'?'\n':' ';i++}}else if(quote){out+=a;i++;if(a==="'"&&b==="'"){out+=b;i++}else if(a==="'")quote=false}else if(a==="'"){quote=true;out+=a;i++}else if(a==='('&&b==='*'){depth=1;out+='  ';i+=2}else if(a==='-'&&b==='-'){while(i<s.length&&s[i]!=='\n'){out+=' ';i++}}else{out+=a;i++}}if(depth||quote)throw Error('unterminated lexical input');return out}
const retained=extractExpressCatalog(text,manifest),native=extractExpressCatalog(masked(text),manifest),{validation:rv,...retainedFields}=retained,{validation:mv,...metadataFields}=meta;deepStrictEqual(retainedFields,metadataFields);
const {validation:nv,...nativeFields}=native;
let differences:string[]=[];function diff(a:any,b:any,p=''){if(a===b)return;if(a&&b&&typeof a==='object'&&typeof b==='object'){const keys=new Set([...Object.keys(a),...Object.keys(b)]);for(const k of keys)diff(a[k],b[k],p+'/'+k)}else differences.push(p)}diff(retainedFields,nativeFields);differences.sort();deepStrictEqual(differences,['/entities/IFCMIRROREDPROFILEDEF/derived/0/expression','/functions/IFCCONSTRAINTSPARAMBSPLINE','/functions/IFCGETBASISSURFACE','/functions/IFCMAKEARRAYOFARRAY'].sort());
const policy=JSON.parse(readFileSync(join(cut,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json'),'utf8'));const projection=renderRustCatalog(native,{maximumSourceBytes:policy.storage.sourceBoundary.maxSourceBytes});
let bytes=0;for(const component of projection.components){const actual=readFileSync(join(dir,'🧩️components',component.folder,'🦀️.rs'),'utf8');strictEqual(component.rust,actual,'component '+component.folder);bytes+=Buffer.byteLength(actual)}
strictEqual(projection.assembler,readFileSync(join(dir,'data.rs'),'utf8'),'assembler');const pack=encodeCatalogPack(nativeFields);deepStrictEqual(decodeCatalogPack(pack),nativeFields);mkdirSync(out,{recursive:true});writeFileSync(join(out,'native.json'),JSON.stringify(nativeFields));writeFileSync(join(out,'native.ifcpack'),pack);
console.log(JSON.stringify({schema:meta.schema,entities:Object.keys(meta.entities).length,types:Object.keys(meta.types).length,functions:Object.keys(meta.functions).length,rules:Object.keys(meta.rules).length,componentCount:projection.components.length,componentBytes:bytes,packBytes:pack.length,differences,sourceSha256:manifest.source.sha256}));
