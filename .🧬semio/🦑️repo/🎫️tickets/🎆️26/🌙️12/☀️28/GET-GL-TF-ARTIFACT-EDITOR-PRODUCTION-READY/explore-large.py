import sys, struct, json, math
def grid(n, m):
    pos=[]; idx=[]
    for j in range(m+1):
        for i in range(n+1):
            pos.append((i/n*0.8, math.sin(i/n*6.28)*0.05, j/m*0.8))
    for j in range(m):
        for i in range(n):
            a=j*(n+1)+i; b=a+1; c=a+n+1; d=c+1
            idx+= [a,c,b,b,c,d]
    return pos, idx
def build(path, nodes, unique):
    pos, idx = grid(25, 5)
    pb = b"".join(struct.pack("<3f", *p) for p in pos); ib = struct.pack("<%dH"%len(idx), *idx)
    ib += b"\0"*(-len(ib)%4)
    blob=bytearray(); views=[]; acc=[]; meshes=[]
    for k in range(nodes if unique else 1):
        o=len(blob); blob+=pb; views.append({"buffer":0,"byteOffset":o,"byteLength":len(pb)})
        o=len(blob); blob+=ib; views.append({"buffer":0,"byteOffset":o,"byteLength":len(idx)*2})
        acc.append({"bufferView":2*k,"componentType":5126,"count":len(pos),"type":"VEC3","min":[0,-0.05,0],"max":[0.8,0.05,0.8]})
        acc.append({"bufferView":2*k+1,"componentType":5123,"count":len(idx),"type":"SCALAR"})
        meshes.append({"primitives":[{"attributes":{"POSITION":2*k},"indices":2*k+1}]})
    side=math.ceil(math.sqrt(nodes))
    ns=[{"name":"tile %d"%k,"mesh":k if unique else 0,"translation":[k%side-side/2,0,k//side-side/2]} for k in range(nodes)]
    doc={"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":list(range(nodes))}],"nodes":ns,"meshes":meshes,"accessors":acc,"bufferViews":views,"buffers":[{"byteLength":len(blob)}]}
    j=json.dumps(doc,separators=(",",":")).encode(); j+=b" "*(-len(j)%4)
    open(path,"wb").write(struct.pack("<III",0x46546C67,2,28+len(j)+len(blob))+struct.pack("<II",len(j),0x4E4F534A)+j+struct.pack("<II",len(blob),0x004E4942)+blob)
    print(path, len(j), len(blob), nodes*len(idx)//3, "triangles")
build(sys.argv[1]+"/large-instanced.glb", 2000, False)
build(sys.argv[1]+"/large-unique.glb", 2000, True)
