import importlib.util,json,sys,os
R="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/"
S=R+"🏅️standards/🔖️v1/🪆️subsets/"
spec_path=S+"🖼️image/🧬️schema/📸️snapshot/🗺️record-spec/🔣️.json"
packs=[S+"🖼️image/🧪️tests/🧫️fixtures/🖼️mutate-semio-image/🎒️.pack.semio",S+"✉️base/📚️examples/🖼️swatch/🖼️assets/🎒️.pack.semio"]
u=importlib.util.spec_from_file_location("rd",R+"🚪️io/💾️binary/🎒️record-document/🐍️.py");rd=importlib.util.module_from_spec(u);u.loader.exec_module(rd)
mode=sys.argv[1]
old=rd.load_record_spec(spec_path)
print("old hash ok",old.schema_hash().hex())
if mode=="check":
    for p in packs:
        d=open(p,"rb").read(); print(os.path.basename(os.path.dirname(p)),rd.encode_pack(old,rd.decode_pack(old,d))==d)
else:
    docs=[(p,rd.decode_pack(old,open(p,"rb").read())) for p in packs]
    j=json.load(open(spec_path,encoding="utf-8"))
    for g in j["graph"]:
        for f in g:
            if f["key"] in("rgba8","icc"): f["shape"]={"kind":"bytes64"}
    probe=json.dumps(j,indent=1,ensure_ascii=False)+"\n"
    tmp="/private/tmp/claude-501/s/428942621170/scratchpad/spec.json"
    j["schemaHash"]="0"*64
    open(tmp,"w",encoding="utf-8").write(json.dumps(j,indent=1,ensure_ascii=False)+"\n")
    rd_spec=rd.RecordSpec(json.load(open(tmp)))
    h=rd_spec.schema_hash().hex(); j["schemaHash"]=h
    open(spec_path,"w",encoding="utf-8").write(json.dumps(j,indent=1,ensure_ascii=False)+"\n")
    new=rd.load_record_spec(spec_path); print("new hash",h)
    for p,d in docs:
        open(p,"wb").write(rd.encode_pack(new,d)); print("wrote",p[-40:])
