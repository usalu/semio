import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./block-brep-carrier-cases.json";
import schema from "./block-brep-carrier-schema.json";
function decode(hex:string) {
 const b=Buffer.from(hex,"hex");if(b.length<13||b.subarray(0,5).toString("hex")!=="5342525001")return null;
 const unit=b[5]!,frame=b[6]!,idLen=b.readUInt16LE(7),packLen=b.readUInt32LE(9);
 if(![1,2].includes(unit)||![1,2].includes(frame)||!idLen||idLen>1024||!packLen||packLen>4194304||13+idLen+packLen!==b.length)return null;
 let sourceId:string;try{sourceId=new TextDecoder("utf-8",{fatal:true}).decode(b.subarray(13,13+idLen))}catch{return null}
 if(!sourceId.trim()||[...sourceId].length>256)return null;
 return {sourceId,unit,frame,packHex:b.subarray(13+idLen).toString("hex")};
}
test("neutral carrier examples agree with SQLite framing",()=>{
 const valid=new Ajv().compile(schema);expect(valid(cases),JSON.stringify(valid.errors)).toBe(true);
 const db=new Database(":memory:");
 try{
  const header=db.query("select hex(substr(?1,1,5)) magic,hex(substr(?1,6,1)) unit,hex(substr(?1,7,1)) frame,hex(substr(?1,8,2)) idlen,hex(substr(?1,10,4)) packlen,length(?1) extent");
  for(const row of cases){
   const b=Buffer.from(row.hex,"hex"),decoded=decode(row.hex);
   expect(decoded!==null,row.id).toBe(row.valid);
   if(row.valid){
    expect(decoded).toEqual({sourceId:row.sourceId,unit:row.unit,frame:row.frame,packHex:row.packHex});
    const h=header.get(b) as {magic:string,unit:string,frame:string,idlen:string,packlen:string,extent:number};
    const id=Buffer.from(row.sourceId!,"utf8"),pack=Buffer.from(row.packHex!,"hex"),n=Buffer.alloc(6);
    n.writeUInt16LE(id.length,0);n.writeUInt32LE(pack.length,2);
    expect(h).toEqual({magic:"5342525001",unit:row.unit!.toString(16).padStart(2,"0").toUpperCase(),frame:row.frame!.toString(16).padStart(2,"0").toUpperCase(),idlen:n.subarray(0,2).toString("hex").toUpperCase(),packlen:n.subarray(2).toString("hex").toUpperCase(),extent:13+id.length+pack.length});
   }
  }
 }finally{db.close()}
});
