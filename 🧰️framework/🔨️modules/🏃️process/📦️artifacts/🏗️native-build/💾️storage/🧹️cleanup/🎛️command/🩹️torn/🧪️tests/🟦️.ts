import{test,expect}from"bun:test";
import Ajv from"ajv";
import{Database}from"bun:sqlite";
import{existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import corpus from"./🔣️.json";
import schema from"../🧬️schema/🔣️.json";
import{decideNativeTornReceiverV1,observeNativeTornReceiverV1,retireNativeTornReceiverV1}from"../🟦️.ts";

test("torn receiver verdict vectors match the schema, an independent SQL oracle and the implementation",()=>{
 const validate=new Ajv({strict:true}).compile(schema.definitions.Case),db=new Database(":memory:"),oracle=db.query(`SELECT CASE WHEN ?1='valid' AND ?2='file' THEN 'intact' WHEN ?3 OR ?4 OR ?5 OR ?2='other' THEN 'refuse' WHEN ?1='absent' AND ?2='absent' THEN 'intact' WHEN ?6 THEN 'retire' ELSE 'defer' END AS verdict`);
 try{for(const row of corpus.cases){expect(validate(row)).toBe(true);expect((oracle.get(row.receipt,row.backing,row.alternate?1:0,row.attached?1:0,row.mounted?1:0,row.exclusive?1:0)as{verdict:string}).verdict).toBe(row.verdict);expect(decideNativeTornReceiverV1(row)).toBe(row.verdict);}}finally{db.close();}
 expect(new Set(corpus.cases.map(row=>row.verdict))).toEqual(new Set(["intact","defer","retire","refuse"]));
});

test("physical receivers observe into the verdict and an unowned torn one is retired for a fresh birth",()=>{
 const parent=mkdtempSync(join(tmpdir(),"semio-torn-")),valid=(authored:unknown)=>(authored as{size?:number}).size!==undefined;
 const at=(name:string)=>{const directory=join(parent,name);mkdirSync(directory);mkdirSync(join(directory,"m"));return{directory,image:join(directory,"fixed.dmg"),receipt:join(directory,"image.json"),root:join(directory,"m")};};
 const observe=(row:ReturnType<typeof at>,exclusive=true,attached=false)=>observeNativeTornReceiverV1({...row,exclusive,validate:valid,attached:()=>attached});
 try{
  const bare=at("bare"),torn=at("torn"),old=at("old"),pair=at("pair"),other=at("other"),mixed=at("mixed"),linked=at("linked"),big=at("big");
  writeFileSync(torn.image,"x");
  writeFileSync(old.image,"x");writeFileSync(old.receipt,'{"version":1}');
  writeFileSync(pair.image,"x");writeFileSync(pair.receipt,'{"size":1}');
  mkdirSync(other.image);
  writeFileSync(mixed.image,"x");writeFileSync(join(mixed.directory,"fixed.dir"),"x");
  writeFileSync(linked.image,"x");symlinkSync(parent,join(linked.root,"link"));
  writeFileSync(big.image,"x");writeFileSync(big.receipt,"x".repeat(5000));
  expect(observe(bare)).toEqual({receipt:"absent",backing:"absent",alternate:false,attached:false,mounted:false,exclusive:true});
  expect(decideNativeTornReceiverV1(observe(bare))).toBe("intact");
  expect(decideNativeTornReceiverV1(observe(bare,true,true))).toBe("refuse");
  expect(decideNativeTornReceiverV1(observe(pair))).toBe("intact");
  expect(decideNativeTornReceiverV1(observe(torn))).toBe("retire");expect(decideNativeTornReceiverV1(observe(torn,false))).toBe("defer");
  expect(observe(old).receipt).toBe("invalid");expect(decideNativeTornReceiverV1(observe(old))).toBe("retire");
  expect(observe(big).receipt).toBe("invalid");
  expect(decideNativeTornReceiverV1(observe(torn,true,true))).toBe("refuse");
  expect(decideNativeTornReceiverV1(observeNativeTornReceiverV1({...torn,exclusive:true,validate:valid,attached:()=>{throw Error("inventory unreadable");}}))).toBe("refuse");
  expect(decideNativeTornReceiverV1(observe(other))).toBe("refuse");expect(decideNativeTornReceiverV1(observe(mixed))).toBe("refuse");
  const gone=retireNativeTornReceiverV1(torn.directory,torn.root);
  expect(gone.removed).toBe(true);expect(existsSync(torn.directory)).toBe(false);expect(existsSync(gone.retained)).toBe(false);
  const kept=retireNativeTornReceiverV1(linked.directory,linked.root);
  expect(kept.removed).toBe(false);expect(existsSync(linked.directory)).toBe(false);expect(existsSync(join(kept.retained,"fixed.dmg"))).toBe(true);
  expect(readdirSync(parent).filter(name=>name.startsWith("torn-"))).toEqual([kept.retained.split("/").pop()]);
 }finally{rmSync(parent,{recursive:true,force:true});}
});
