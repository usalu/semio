"""🏐 Eighteen individually sewn curved strips in six alternating beach-ball panels."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-80-study"
def beach(s,longitudinal,cross):
    f=Fig("beach-volleyball","🪑️objects/beach-volleyball",s,pen=.00023)
    faces=[((1,0,0),(0,1,0),(0,0,1)),((-1,0,0),(0,0,1),(0,1,0)),((0,1,0),(0,0,1),(1,0,0)),((0,-1,0),(1,0,0),(0,0,1)),((0,0,1),(1,0,0),(0,1,0)),((0,0,-1),(0,1,0),(1,0,0))]
    for j,(normal,axis,along) in enumerate(faces):
        for k in range(3):
            bone=f"panel-{j*3+k+1}";vs=[];ts=[]
            for row in range(longitudinal+1):
                t=-1+2*row/longitudinal
                for col in range(cross+1):
                    u=-1+2*(k+col/cross)/3
                    q=[normal[d]+u*axis[d]+t*along[d] for d in range(3)];r=.10655/math.sqrt(sum(x*x for x in q));vs.append([round(x*r,6) for x in q])
            def pos(y,x):return y*(cross+1)+x
            for y in range(longitudinal):
                for x in range(cross):
                    a,b,c,d=pos(y,x),pos(y,x+1),pos(y+1,x+1),pos(y+1,x)
                    ts.extend([[a,b,c],[a,c,d]])
            edge=[pos(0,x) for x in range(cross)]+[pos(y,cross) for y in range(longitudinal)]+[pos(longitudinal,x) for x in range(cross,0,-1)]+[pos(y,0) for y in range(longitudinal,0,-1)]
            i=len(vs);vs.append([0,0,0]);ts.extend([[b,a,i] for a,b in zip(edge,edge[1:]+edge[:1])])
            c=("mustard-flat","teal-flat","cream")[(k+j)%3];m="cover-blue" if c=="teal-flat" else "cover-yellow"
            f.solid(bone,"polyhedron",bone,c,m,"body",{"vertices":vs,"triangles":ts})
            basis=f.rest[bone];axes=[basis[a] for a in ("u","v","w")]
            def world(v):return [sum(v[j]*axes[j][i] for j in range(3)) for i in range(3)]
            for h in range(cross):
                sections=[]
                for row in range(longitudinal+1):
                    a,b=vs[pos(row,h)],vs[pos(row,h+1)]
                    point=[(a[i]+b[i])*.5 for i in range(3)];span=kit.sub(b,a);rad=kit.unit(point)
                    sections.append(f.section(bone,kit.add(basis["o"],world(point)),math.sqrt(kit.dot(span,span))*.502,.0003,4,world(span),world(rad)))
                centre=world(vs[pos(longitudinal//2,h)])
                for view,depth in [("elevation",-centre[2]),("front",centre[0]),("plan",centre[1])]:
                    f._loft(bone+"-strip-"+str(h),bone,sections,c,m,3+depth,"body",(view,),False,{})
    ch=decisions(("Six patch groups with three sewn strips in each.","Sechs Feldgruppen mit je drei genähten Streifen."),("The panel groups turn across neighbouring faces.","Die Bahnen wechseln an benachbarten Flächen ihre Richtung."),(f"{longitudinal} subdivisions per long edge.",f"{longitudinal} Unterteilungen je Längskante."),("Individual stitch holes are omitted.","Einzelne Stichlöcher entfallen."))
    f.write(ch,ch,{"en":"Stitched beach volleyball.","de":"Genähter Beachvolleyball."} if s==50 else None)
if __name__=="__main__":
    beach(50,12,4)
    beach(100,10,4)
    beach(200,8,2)
    beach(500,6,2)
