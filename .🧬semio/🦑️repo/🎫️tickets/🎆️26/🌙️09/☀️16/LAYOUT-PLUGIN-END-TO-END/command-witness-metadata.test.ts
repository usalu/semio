import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{readFileSync}from"node:fs";
import Ajv from"ajv";

test("command metadata vectors match schema and independent SQL admission",()=>{const base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/",rows=JSON.parse(readFileSync(base+"🧪️metadata-cases.json","utf8")),schema=JSON.parse(readFileSync(base+"🧪️metadata-cases.schema.json","utf8"));expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);const db=new Database(":memory:");try{for(const row of rows){const result=db.query("select (kind != 28 and (metadata = 0 or (kind = 1 and metadata = 1 and negotiated = 1))) accepted, (kind = 1 and metadata = 1 and negotiated = 1) witness from (select ?1 kind, ?2 metadata, ?3 negotiated)").get(row.kind,row.metadata,Number(row.negotiated)) as{accepted:number;witness:number};expect(Boolean(result.accepted)).toBe(row.accepted);expect(Boolean(result.witness)).toBe(row.witness);}}finally{db.close();}});
