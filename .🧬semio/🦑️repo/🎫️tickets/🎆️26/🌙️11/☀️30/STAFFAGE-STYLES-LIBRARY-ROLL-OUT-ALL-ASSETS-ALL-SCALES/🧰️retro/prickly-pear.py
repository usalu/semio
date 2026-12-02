"""🌵 Jointed prickly pear with flattened cactus pads, areoles and russet fruit."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-24-study"
SLUG="prickly-pear"
PADS=[("a1",.48,.152),("a11",.42,.143),("a111",.36,.127),("a112",.36,.121),("a1121",.24,.088),("a12",.42,.139),("a121",.36,.12),("a2",.48,.15),("a21",.42,.14),("a211",.36,.123),("a22",.42,.142),("b1",.48,.154),("b11",.42,.14),("b111",.36,.124),("b112",.36,.123),("b1121",.24,.088),("b12",.42,.135),("b121",.36,.122),("b2",.48,.15),("b21",.42,.141),("b22",.42,.14),("c1",.48,.157),("c11",.42,.139),("c111",.36,.128),("c12",.42,.136),("c121",.36,.124),("c1211",.24,.087),("c2",.48,.15),("c21",.42,.143),("c22",.42,.139),("d1",.48,.148),("d11",.42,.142),("d111",.36,.122),("d1111",.24,.085),("d12",.42,.142),("d121",.36,.12),("d13",.42,.134),("d131",.36,.123),("e1",.48,.152),("e11",.42,.135)]
FRUIT=["a111","a112","a121","b111","b121","c111","c121","d111"]


def opuntia(s,marks,fruit,retain):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.026,100:.020,200:.015,500:.011}[s])
    f.stack("woody-foot","trunk",[(0,0,.146,.122,3),(.11,.01,.139,.111,3),(.37,-.012,.107,.099,3),(.69,0,.097,.083,3),(.76,0,.08,.065,3)],"brown-black","opuntia-wood",1)
    for i,ln in enumerate([.50,.50,.50,.55],1):
        f.limb("thick-stem-"+str(i),"stem-"+str(i),[(0,0,.056,.067,3),(.22*ln,0,.064,.107,3),(.55*ln,0,.065,.132,3),(.78*ln,0,.057,.118,3),(ln,0,.035,.065,3)],"burnt-orange-flat" if i==3 else "teal-flat","opuntia-cladode",1.3+i*.038)
    for i,(tag,length,width) in enumerate(PADS):
        if tag in retain:continue
        bone="pad-"+tag
        f.limb("paddle-"+tag,bone,[(0,0,.027,.29*width,3),(.17*length,0,.043,.66*width,3),(.43*length,0,.052,width,3),(.68*length,0,.051,.99*width,3),(.84*length,0,.046,.83*width,3),(.98*length,0,.027,.49*width,3),(length,0,.014,.24*width,3)],"mustard-flat" if i%6==4 else "teal-flat","opuntia-cladode",1.6+i*.025)
        for j,(t,u) in enumerate(marks):
            f.board(f"areole-{tag}-{j}",bone,[(t*length-.006,u*width),(t*length,u*width-.007),(t*length+.007,u*width),(t*length,u*width+.007)],.052,.055,"cream","opuntia-cladode",2.84,role="detail")
    for tag in FRUIT:
        for j in fruit:
            k=tag+"-"+str(j)
            f.limb("cactus-pear-"+k,"fruit-"+k,[(0,0,.011,.014,3),(.025,0,.031,.034,3),(.057,0,.032,.035,3),(.079,0,.022,.023,3),(.083,0,.014,.016,3)],"burnt-orange-flat","opuntia-fruit",3.1)
    ch=decisions(("Prickly pear with overlapping oval pads, cream areoles and russet fruit.","Feigenkaktus mit überlappenden ovalen Gliedern, cremefarbenen Areolen und rostroten Früchten."),("Four low basal stems support five branching pad chains.","Vier basale Triebe tragen fünf verzweigte Gliederketten."),(f"{len(PADS)-len(retain)} pads with {len(marks)} areoles each and {len(fruit)} fruit per cluster.",f"{len(PADS)-len(retain)} Glieder mit je {len(marks)} Areolen und {len(fruit)} Früchten je Gruppe."),("Individual glochids are omitted.","Einzelne Glochidien entfallen."))
    f.write(ch,ch,{"en":"Jointed prickly pear with patterned pads and red fruit.","de":"Gegliederter Feigenkaktus mit gemusterten Gliedern und roten Früchten."} if s==50 else None)


if __name__=="__main__":
    opuntia(50,[(.32,-.31),(.49,.29),(.65,-.27),(.84,.15)],[1,2,3],[])
    opuntia(100,[(.41,-.24),(.68,.21)],[1,2],[])
    opuntia(200,[(.56,.04)],[1],["a22","b22","c22","d131"])
    opuntia(500,[],[1],["a22","b21","b22","c21","c22","d121","d131","e11"])
