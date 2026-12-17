import json,sys,os,re
A="✏️s/🔌️plugins/🏗️fem/🗿️artifacts/"
SUB="🏅️standards/🔖️1/🪆️subsets/"
def block(obj, indent):
    text=json.dumps(obj,indent=2,ensure_ascii=False)
    pad=" "*indent
    return "\n".join((pad+l) if i else l for i,l in enumerate(text.split("\n")))
def match_end(s,start):
    depth=0;i=start;instr=False
    while i<len(s):
        c=s[i]
        if instr:
            if c=="\\": i+=1
            elif c=='"': instr=False
        else:
            if c=='"': instr=True
            elif c=="{": depth+=1
            elif c=="}":
                depth-=1
                if depth==0: return i+1
        i+=1
    raise SystemExit("unbalanced")
def insert_after(s, scope_pat, anchor_key, new_items, from_pos=0):
    """finds scope marker, then the first anchor key object after it, inserts new items after that property."""
    sp=s.find(scope_pat,from_pos)
    if sp<0: raise SystemExit("scope "+scope_pat)
    ak=s.find('"'+anchor_key+'": {',sp)
    if ak<0: raise SystemExit("anchor "+anchor_key)
    line_start=s.rfind("\n",0,ak)+1
    indent=ak-line_start
    end=match_end(s,s.find("{",ak))
    ins=""
    for k,v in new_items:
        ins+=",\n"+" "*indent+json.dumps(k)+": "+block(v,indent)
    return s[:end]+ins+s[end:]
def ref(kind,domain,label_en,label_de,order,group):
    return {"type":"string","default":"","x-semio-ui":{"widget":"reference","role":"target","label":{"en":label_en,"de":label_de},"ref":{"kind":kind,"domain":domain,"granularity":kind},"group":group,"order":order}}
def count(label_en,label_de,desc_en,desc_de,order,group):
    return {"type":"integer","format":"uint64","minimum":0,"default":0,"x-semio-ui":{"widget":"stepper","role":"value","label":{"en":label_en,"de":label_de},"description":{"en":desc_en,"de":desc_de},"step":1,"precision":0,"group":group,"order":order}}
EDGE2={"type":"object","additionalProperties":False,"properties":{
 "regionId":ref("region","fem2d","Region","Bereich",0,"edge"),
 "index":count("Boundary edge","Randkante","Index of the boundary edge of the region: outline edges first, then hole edges.","Index der Randkante des Bereichs: zuerst die Aussenkanten, dann die Lochkanten.",1,"edge"),
 "endNodeId":ref("node","fem2d","End node","Endknoten",2,"edge")},
 "default":{},
 "x-semio-ui":{"role":"value","label":{"en":"Support line","de":"Linienlager"},"description":{"en":"Spreads the support over every mesh node of a region boundary edge, or of the segment from the support node to the end node; empty means a point support.","de":"Verteilt das Lager auf jeden Netzknoten einer Randkante eines Bereichs oder der Strecke vom Lagerknoten zum Endknoten; leer bedeutet ein Punktlager."},"group":"record","order":50}}
FACE3={"type":"object","additionalProperties":False,"properties":{
 "solidId":ref("solid","fem3d","Solid","Volumenkörper",0,"face"),
 "index":count("Face","Fläche","Index of the face: 0 the base, 1 the top, 2 and up the side walls over the footprint edges.","Index der Fläche: 0 die Basis, 1 die Oberseite, ab 2 die Seitenwände über den Grundrisskanten.",1,"face")},
 "default":{},
 "x-semio-ui":{"role":"value","label":{"en":"Support face","de":"Flächenlager"},"description":{"en":"Spreads the support over every mesh node of a face of a solid; empty means a point support.","de":"Verteilt das Lager auf jeden Netzknoten einer Fläche eines Volumenkörpers; leer bedeutet ein Punktlager."},"group":"record","order":50}}
def patch2():
    lab=lambda en,de:{"label":{"en":en,"de":de},"widget":"stepper"}
    return [("edgeRegionId",{"type":"string","x-semio-ui":{"label":{"en":"Edge region","de":"Kantenbereich"}}}),
            ("edgeIndex",{"type":"integer","format":"uint64","minimum":0,"x-semio-ui":lab("Boundary edge","Randkante")}),
            ("edgeEndNodeId",{"type":"string","x-semio-ui":{"label":{"en":"End node","de":"Endknoten"}}})]
def patch3():
    return [("faceSolidId",{"type":"string","x-semio-ui":{"label":{"en":"Face solid","de":"Flächenkörper"}}}),
            ("faceIndex",{"type":"integer","format":"uint64","minimum":0,"x-semio-ui":{"label":{"en":"Face","de":"Fläche"},"widget":"stepper"}})]
def run(dim):
    root=A+("◻️2d/" if dim==2 else "🧊️3d/")+SUB
    key="edge" if dim==2 else "face"
    obj=EDGE2 if dim==2 else FACE3
    pf="Fem2dSupportPatch" if dim==2 else "Fem3dSupportPatch"
    pnew=patch2() if dim==2 else patch3()
    def upd(rel,fn):
        p=root+rel
        s=open(p,encoding="utf8",newline="").read()
        crlf="\r\n" in s
        s=s.replace("\r\n","\n")
        s=fn(s)
        if crlf: s=s.replace("\n","\r\n")
        open(p,"w",encoding="utf8",newline="").write(s)
        print("ok",rel[-60:])
    for rel in ["🌐️any/🧬️schema/🔣️.json","🌐️any/🧬️schema/📸️snapshot/🔣️.json"]:
        upd(rel,lambda s:insert_after(s,'"FemSupport": {','spring',[(key,obj)]))
    upd("🌐️any/🧬️schema/🔺️diff/🔣️.json",lambda s:insert_after(insert_after(s,'"FemSupport": {','spring',[(key,obj)]),'"'+pf+'": {','springRz',pnew))
    m="🛡️boundary/🧬️schema/🧬️mutations/"
    upd(m+"🛡️create-support/🧬️schema/🔣️.json",lambda s:insert_after(s,'"support": {','spring',[(key,obj)]))
    upd(m+"🔁️replace-support/🧬️schema/🔣️.json",lambda s:insert_after(s,'"newSupport": {','spring',[(key,obj)]))
    upd(m+"🩹️change-support/🧬️schema/🔣️.json",lambda s:insert_after(s,'"patch": {','springRz',pnew))
run(int(sys.argv[1]))
