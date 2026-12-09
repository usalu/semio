import {gzipSync,gunzipSync} from 'node:zlib';
import schema from './🧬️schema/🔣️.json' with {type:'json'};
const limit=schema.$defs.Policy.const.maximumExpandedBytes,compressedLimit=schema.$defs.Policy.const.maximumCompressedBytes,wireLimit=schema.properties.data.maxLength,pattern=/^[A-Za-z0-9+/]*={0,2}$/u;
/** 📦️ Compresses one bounded compiler-captured metadata value for the sealed bundle. */
export function encodeCapturedMetadataV1(value){
 const bytes=Buffer.from(JSON.stringify(value));
 if(!bytes.length||bytes.length>limit)throw Error('Captured metadata expanded byte limit exceeded');
 const compressed=gzipSync(bytes),data=compressed.toString('base64');
 if(compressed.length>compressedLimit||data.length>wireLimit)throw Error('Captured metadata wire limit exceeded');
 return {encoding:'gzip-base64',version:1,bytes:bytes.length,data};
}
/** 🔓️ Reads only a closed bounded gzip wire or a loader-owned object. */
export function decodeCapturedMetadataV1(value){
 if(value===undefined)return undefined;
 if(!value||typeof value!=='object'||Array.isArray(value))throw Error('Captured metadata object required');
 if(!Object.hasOwn(value,'encoding'))return value;
 if(Object.keys(value).sort().join(',')!=='bytes,data,encoding,version'||value.encoding!=='gzip-base64'||value.version!==1||!Number.isSafeInteger(value.bytes)||value.bytes<1||value.bytes>limit||typeof value.data!=='string'||value.data.length<4||value.data.length>wireLimit||!pattern.test(value.data))throw Error('Closed captured metadata wire required');
 const compressed=Buffer.from(value.data,'base64');
 if(compressed.toString('base64')!==value.data||compressed.length>compressedLimit)throw Error('Canonical captured metadata wire required');
 const bytes=gunzipSync(compressed,{maxOutputLength:value.bytes});
 if(bytes.length!==value.bytes)throw Error('Captured metadata byte identity changed');
 const decoded=JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(bytes));
 if(!decoded||typeof decoded!=='object'||Array.isArray(decoded))throw Error('Captured metadata object required');
 return decoded;
}
