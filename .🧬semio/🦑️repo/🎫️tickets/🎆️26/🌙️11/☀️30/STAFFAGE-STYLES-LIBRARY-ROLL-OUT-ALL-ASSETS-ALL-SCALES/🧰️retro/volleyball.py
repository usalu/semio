"""🏐 Eight spiralling microfiber gores meet at the indoor ball's opposing poles."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-80-study"
def indoor(s,rings,columns,twist):
    f=Fig("volleyball","🪑️objects/volleyball",s,pen=.0002);r=.105
    palette=["mustard-flat","teal-flat","mustard-flat","burnt-orange-flat","mustard-flat","teal-flat","mustard-flat","burnt-orange-flat"]
    for k,color in enumerate(palette):
        bone="panel-"+str(k+1);v=[[0,-r,0]];tri=[]
        for j in range(1,rings):
            t=j/rings;lat=math.pi*(t-.5)
            for i in range(columns+1):
                lon=(k+i/columns)*math.pi/4+twist*math.sin(math.pi*(t-.5))
                v.append([round(r*math.cos(lat)*math.cos(lon),6),round(r*math.sin(lat),6),round(r*math.cos(lat)*math.sin(lon),6)])
        def ix(j,i):return 1+(j-1)*(columns+1)+i
        north=len(v);v.append([0,r,0]);centre=len(v);v.append([0,0,0])
        for i in range(columns):
            tri.extend([[0,ix(1,i),ix(1,i+1)],[north,ix(rings-1,i+1),ix(rings-1,i)]])
        for j in range(1,rings-1):
            for i in range(columns):
                a,b,c,d=ix(j,i),ix(j,i+1),ix(j+1,i+1),ix(j+1,i)
                tri.extend([[a,c,b],[a,d,c]])
        edge=[0]+[ix(j,0) for j in range(1,rings)]+[north]+[ix(j,columns) for j in range(rings-1,0,-1)]
        tri.extend([[b,a,centre] for a,b in zip(edge,edge[1:]+edge[:1])])
        f.solid(bone,"polyhedron",bone,color,"cover-yellow" if k%2==0 else "cover-blue","body",{"vertices":v,"triangles":tri})
        bs=f.rest[bone];axes=[bs[a] for a in ("u","v","w")]
        def world(v):return [sum(v[j]*axes[j][i] for j in range(3)) for i in range(3)]
        for col in range(columns):
            sections=[]
            for j in range(rings+1):
                t=max(.001,min(.999,j/rings));lat=math.pi*(t-.5);lon=(k+(col+.5)/columns)*math.pi/4+twist*math.sin(math.pi*(t-.5))
                co,si=math.cos(lon),math.sin(lon);cl,sl=math.cos(lat),math.sin(lat);da=math.pi/(8*columns)
                at=[r*cl*co*math.cos(da),r*sl,r*cl*si*math.cos(da)]
                sections.append(f.section(bone,kit.add(bs["o"],world(at)),r*cl*math.sin(da)*1.003,.00025,4,world([-si,0,co]),world([cl*co,sl,cl*si])))
            centre=world(v[ix(rings//2,col)])
            for view,depth in [("elevation",-centre[2]),("front",centre[0]),("plan",centre[1])]:
                f._loft(bone+"-gore-"+str(col),bone,sections,color,"cover-yellow" if k%2==0 else "cover-blue",3+depth,"body",(view,),False,{})
    ch=decisions(("Eight sweeping gores meet at two poles.","Acht geschwungene Bahnen treffen sich an zwei Polen."),("Alternating ochre, teal and orange panels reveal the ball's rotation.","Ockerfarbene, petrolfarbene und orange Bahnen zeigen die Drehung."),(f"{rings} meridional sections.",f"{rings} Abschnitte je Meridian."),("Microfibre dimples are omitted.","Einzelne Mikrofasernoppen entfallen."))
    f.write(ch,ch,{"en":"Eight-panel indoor volleyball.","de":"Hallenvolleyball mit acht Feldern."} if s==50 else None)
if __name__=="__main__":
    indoor(50,16,5,1.08)
    indoor(100,14,4,1.05)
    indoor(200,12,3,1.02)
    indoor(500,10,2,1.0)
