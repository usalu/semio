"""🧱 Lays the stage `lane-tests-ask-what-the-pool-does-stage` from live's text. usage, from the checkout root: python3 -I lay-lane-tests-stage.py"""
import hashlib,json,os,shutil,sys
NAME="lane-tests-ask-what-the-pool-does-stage";S=os.path.expanduser("~/.local/share/semio/"+NAME)
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/"
image=L+"🏊️pool/🧩️image/🟦️.ts";holder=L+"📤️retention/🧪️tests/🪦️dead-holder/🟦️.ts";gone=L+"🏊️pool/🧪️tests/⏳️birth-wait/🟦️.ts"
if os.path.exists(S):shutil.rmtree(S)
os.makedirs(S+"/base");bases={}
def base(path):
 raw=open(path,"rb").read();digest=hashlib.sha256(raw).hexdigest();open(S+"/base/"+digest,"wb").write(raw);bases[path]=digest;return raw.decode()
def put(path,text):
 os.makedirs(os.path.dirname(S+"/tree/"+path),exist_ok=True);open(S+"/tree/"+path,"w",encoding="utf8").write(text)
def once(text,old,new):
 if text.count(old)!=1:sys.exit(f"{text.count(old)} matches for {old[:80]!r}")
 return text.replace(old,new)
text=base(image);a=text.index("const relocations=new Map<string,Promise<readonly string[]>>();");b=text.index("/** 🌱️ Makes the image of one lane exist before its first byte is written");text=text[:a]+text[b:]
if "relocations" in text or "InBackgroundV1" in text:sys.exit("still used")
put(image,text)
text=base(holder)
text=once(text,'test("authenticated target evidence and ledgers settle before trimming",async()=>{expect(new Ajv({strict:true}).validate(fixtureSchema,fixture)).toBe(true);const db=new Database(":memory:");try{db.exec("create table verdict(mode text, removed integer)");for(const row of fixture.cases){const root=scratch()','test("the authored verdicts are closed under their schema and only valid evidence lets a lane go",()=>{expect(new Ajv({strict:true}).validate(fixtureSchema,fixture)).toBe(true);const db=new Database(":memory:");try{db.exec("create table verdict(mode text, removed integer)");for(const row of fixture.cases)db.query("insert into verdict values(?,?)").run(row.mode,row.removed);expect((db.query("select count(*) as n from verdict where removed != (mode = ?)").get("valid")as{n:number}).n).toBe(0);}finally{db.close();}});\n\ntest.each(fixture.cases.map(row=>[row.mode,row] as const))("authenticated target evidence and ledgers settle before trimming: %s",async(_,row)=>{const root=scratch()')
text=once(text,'db.query("insert into verdict values(?,?)").run(row.mode,result.removed);expect(result.removed,row.id)','expect(result.removed,row.id)')
text=once(text,'finally{rmSync(root,{recursive:true,force:true});}}expect((db.query("select count(*) as n from verdict where removed != (mode = ?)").get("valid")as{n:number}).n).toBe(0);}finally{db.close();}});','finally{rmSync(root,{recursive:true,force:true});}},120000);')
put(holder,text);base(gone)
json.dump({"version":1,"id":NAME,"lane":"agent","title":"Lane tests ask what the pool does: no image wait in TypeScript, one test per evidence case","bases":bases,"deletes":[gone]},open(S+"/stage.json","w"),ensure_ascii=False,indent=1);print(S)
