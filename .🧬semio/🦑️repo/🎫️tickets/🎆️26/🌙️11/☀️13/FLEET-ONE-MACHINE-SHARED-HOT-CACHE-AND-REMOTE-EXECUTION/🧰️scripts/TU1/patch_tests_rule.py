import json
W='/Users/ueli/semio-wave-sp/1205/TU1/w/'
A='🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/'
p=W+A+'🧪️tests/🔣️.json'
t=open(p,encoding='utf8').read()
anchor='  "source": "pub const VALUE:u8=1;\\n",\n'
assert t.count(anchor)==1
D={"maxSourceBytes":262144,"maxSourceFiles":32,"maxActiveLines":4000}
R1={"maxSourceBytes":1000000,"maxSourceFiles":50,"maxActiveLines":9000}
R2={"maxSourceBytes":500000,"maxSourceFiles":40,"maxActiveLines":7000}
R3={"maxSourceBytes":700000,"maxSourceFiles":60,"maxActiveLines":6000}
def row(m,p,t_,k,l): return {"manifest":m,"packageName":p,"target":t_,"kind":k,**l}
rows=[row("a/Cargo.toml","a","a","library",R1),row("a/Cargo.toml","a","tool","binary",R2),row("b/Cargo.toml","b","b","library",R3)]
def case(id,m,p,t_,k,e): return {"id":id,"unit":{"manifest":m,"packageName":p,"target":t_,"kind":k},"expected":e}
cases=[
 case("library-own-row","a/Cargo.toml","a","a","library",R1),
 case("library-test-harness-takes-the-library-row","a/Cargo.toml","a","a","test",R1),
 case("binary-test-harness-takes-the-binary-row","a/Cargo.toml","a","tool","test",R2),
 case("integration-test-takes-the-crate-library-row","a/Cargo.toml","a","smoke","test",R1),
 case("binary-own-row","a/Cargo.toml","a","tool","binary",R2),
 case("binary-of-another-target-has-no-row","a/Cargo.toml","a","other","binary",D),
 case("second-crate-test-harness","b/Cargo.toml","b","b","test",R3),
 case("crate-without-row-keeps-the-default","c/Cargo.toml","c","c","test",D),
 case("manifest-must-match","x/Cargo.toml","a","a","test",D),
 case("package-must-match","a/Cargo.toml","other","a","test",D),
 case("build-script-has-no-row","a/Cargo.toml","a","build-script-build","build-script",D),
]
block='  "selection": {\n    "default": '+json.dumps(D)+',\n    "authored": [\n'+',\n'.join('      '+json.dumps(r,ensure_ascii=False) for r in rows)+'\n    ],\n    "cases": [\n'+',\n'.join('      '+json.dumps(c,ensure_ascii=False) for c in cases)+'\n    ]\n  },\n'
t=t.replace(anchor,block+anchor)
json.loads(t)
open(p,'w',encoding='utf8').write(t)

p=W+A+'🧪️tests/🟦️.ts'
t=open(p,encoding='utf8').read()
t+='''
test("a test unit takes the authored row of the unit it tests and the schema admits no row of its own",()=>{
 const selection=corpus.selection,limits=(row:{maxSourceBytes:number;maxSourceFiles:number;maxActiveLines:number})=>({maxSourceBytes:row.maxSourceBytes,maxSourceFiles:row.maxSourceFiles,maxActiveLines:row.maxActiveLines});
 const authored={version:1 as const,...selection.default,unitLimits:selection.authored.map(row=>({...row}))};
 expect(new Ajv({strict:false}).compile(schema)(authored)).toBe(true);
 const db=new Database(":memory:");
 try{
  db.run("CREATE TABLE rows(manifest TEXT,package TEXT,target TEXT,kind TEXT,bytes INT,files INT,lines INT)");
  const insert=db.query("INSERT INTO rows VALUES(?,?,?,?,?,?,?)");
  for(const row of selection.authored)insert.run(row.manifest,row.packageName,row.target,row.kind,row.maxSourceBytes,row.maxSourceFiles,row.maxActiveLines);
  const oracle=db.query(`SELECT bytes AS maxSourceBytes,files AS maxSourceFiles,lines AS maxActiveLines FROM (SELECT *,CASE WHEN ?4='test' THEN CASE WHEN kind='library' AND target=?3 THEN 0 WHEN kind='binary' AND target=?3 THEN 1 WHEN kind='library' THEN 2 END ELSE CASE WHEN kind=?4 AND target=?3 THEN 0 END END AS rank FROM rows WHERE manifest=?1 AND package=?2) WHERE rank IS NOT NULL ORDER BY rank LIMIT 1`);
  for(const row of selection.cases){
   const unit=row.unit,expected=limits(row.expected),sql=oracle.get(unit.manifest,unit.packageName,unit.target,unit.kind) as ReturnType<typeof limits>|null;
   expect(limits(sql??selection.default),row.id).toEqual(expected);
   expect(limits(effectiveCargoSourceBoundaryV1(authored,null as never,unit)),row.id).toEqual(expected);
  }
 }finally{db.close();}
 expect(new Ajv({strict:false}).compile(schema)({...authored,unitLimits:[{...selection.authored[0]!,kind:"test"}]})).toBe(false);
 expect(()=>effectiveCargoSourceBoundaryV1({...authored,unitLimits:[...selection.authored,{...selection.authored[0]!,maxSourceFiles:7}]},null as never,selection.cases[1]!.unit)).toThrow("Ambiguous authored Cargo compiler unit Source boundary");
});
'''
open(p,'w',encoding='utf8').write(t)
print('ok')
