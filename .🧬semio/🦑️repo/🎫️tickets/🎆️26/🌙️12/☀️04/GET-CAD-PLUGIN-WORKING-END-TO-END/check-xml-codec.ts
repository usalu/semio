import{readFileSync}from"node:fs";
import{resolve}from"node:path";
import{SaxesParser}from"saxes";
import Ajv from"ajv";
const root=resolve(import.meta.dir,"../../../../../../.."),dir=resolve(root,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot"),rows=JSON.parse(readFileSync(resolve(dir,"🧪️codec.json"),"utf8")),schema=JSON.parse(readFileSync(resolve(dir,"🔣️.json"),"utf8")),source=readFileSync(resolve(dir,"🦀️.rs"),"utf8"),width=schema.$defs.Format.const.attributeLineWidth;
const validate=new Ajv({strict:true}).compile(schema.$defs.CodecCases);if(!validate(rows))throw Error("XML codec vectors violate schema: "+JSON.stringify(validate.errors));
if(!source.includes(`const XML_ATTRIBUTE_LINE_WIDTH: usize = ${width};`))throw Error("Rust format width differs from schema");
for(const row of rows.escapes){let text="",attribute="";const parser=new SaxesParser();parser.on("text",value=>text+=value);parser.on("opentag",tag=>{attribute=String(tag.attributes.a??"")});parser.write(row.mode==="attribute"?`<e a="${row.encoded}"/>`:`<e>${row.encoded}</e>`).close();if((row.mode==="attribute"?attribute:text)!==row.input)throw Error("Independent XML parser rejected "+JSON.stringify(row));}
for(const row of rows.wraps)if((row.column+1+row.rendered+row.closing>width)!==row.wrap)throw Error("Wrap oracle mismatch");
console.log(`XML codec: ${rows.escapes.length} independent parser vectors; ${rows.wraps.length} width vectors.`);
