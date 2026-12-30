"""🔎 Measures raw source face degeneracy without invoking the preview implementation."""
import ast, collections, hashlib, math, re
from pathlib import Path
root = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official-cert')
for name,face,points in [('Building-Hvac.ifc',108,109),('Infra-Road.ifc',480,481),('Building-Structural.ifc',84,85),('Building-Landscaping.ifc',71,72)]:
    raw=(root/name).read_bytes(); text=raw.decode(); record=lambda n: re.search(rf'#{n}\s*=\s*IFC\w+\((.*?)\);',text,re.I|re.S).group(1)
    def fields(s):
        parts=[]; start=depth=0
        for i,c in enumerate(s):
            if c=='(': depth+=1
            elif c==')': depth-=1
            elif c==',' and depth==0: parts.append(s[start:i]); start=i+1
        return parts+[s[start:]]
    f=fields(record(face)); coords=ast.literal_eval(fields(record(points))[0]); triangles=ast.literal_eval(f[3]); zero=[]; incidence=collections.Counter(); normals=ast.literal_eval(f[1]) if f[1]!='$' else None
    for i,tri in enumerate(triangles):
        a,b,c=[coords[n-1] for n in tri]; u=[b[j]-a[j] for j in range(3)];v=[c[j]-a[j] for j in range(3)];cross=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]]
        if math.hypot(*cross)==0:zero.append((i+1,tri,[a,b,c]))
        for x,y in zip(tri,(tri[1],tri[2],tri[0])):incidence[tuple(sorted((tuple(coords[x-1]),tuple(coords[y-1]))))]+=1
    print({'file':name,'sha256':hashlib.sha256(raw).hexdigest(),'face':face,'points':len(coords),'triangles':len(triangles),'normals':len(normals) if normals else 0,'closed':f[2],'pnIndex':f[4][:120] if len(f)>4 else None,'zero':zero[:8],'zeroCount':len(zero),'edgeIncidence':dict(collections.Counter(incidence.values()))})
    candidates={tuple(coords[n-1]) for _,tri,_ in zero for n in tri}
    for i,tri in enumerate(triangles):
        if any(z[0]==i+1 for z in zero): continue
        for a,b in zip(tri,(tri[1],tri[2],tri[0])):
            pa,pb=coords[a-1],coords[b-1]
            for candidate in candidates:
                axes=[j for j in range(3) if pa[j]!=pb[j]]
                if len(axes)!=1: continue
                axis=axes[0]
                if all(candidate[j]==pa[j] for j in range(3) if j!=axis) and min(pa[axis],pb[axis])<candidate[axis]<max(pa[axis],pb[axis]):
                    matching=[n+1 for n,p in enumerate(coords) if tuple(p)==candidate and (not normals or normals[n]==normals[a-1])]
                    print({'splitTriangle':i+1,'edge':[a,b],'point':candidate,'flatTriangleNormals':not normals or normals[tri[0]-1]==normals[tri[1]-1]==normals[tri[2]-1],'matchingNormalCandidates':matching})
