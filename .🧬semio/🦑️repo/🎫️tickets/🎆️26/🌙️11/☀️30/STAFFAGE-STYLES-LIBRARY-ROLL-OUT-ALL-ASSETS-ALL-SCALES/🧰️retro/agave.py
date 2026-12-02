"""🌵 Blue agave rosette cut into angular blue-green screen-print blades."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-16-study"
SLUG="agave"
BLADES=[
    (1,.59,.63,.104),(2,.58,.58,.109),(3,.56,.58,.125),(4,.57,.60,.126),(5,.59,.55,.118),(6,.60,.60,.113),
    (7,.57,.56,.117),(8,.58,.58,.122),(9,.58,.58,.116),(10,.57,.57,.112),(11,.57,.55,.115),(12,.58,.58,.121),
    (13,.56,.55,.112),(14,.56,.55,.115),(15,.55,.53,.107),(16,.55,.55,.117),(17,.54,.53,.104),(18,.53,.53,.105),
    (19,.53,.52,.109),(20,.52,.51,.103),(21,.52,.51,.096),(22,.51,.49,.092),(23,.51,.49,.092),(24,.50,.48,.086),
    (25,.49,.48,.084),(26,.48,.46,.082),(27,.47,.45,.078),(28,.46,.46,.079)]


def rosette(s,kept,midribs,edge):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.065}[s])
    f.stack("basal-heart","caudex",[(-.012,0,.131,.126,3),(.11,0,.148,.143,3),(.254,0,.087,.086,3)],"burnt-orange-flat","agave-caudex",1)
    for i,a,b,w in BLADES:
        if i not in kept:continue
        name=f"leaf-{i:02}";base=name+"-a";tip=name+"-b";rank=2+i*.08
        ink="teal-flat" if i%4!=0 else "mustard-flat"
        f.limb("blade-base-"+str(i),base,[(0,0,.025,.044,3),(.18*a,.009,.035,.84*w,3),(.53*a,.014,.032,w,3),(a,.003,.022,.78*w,3)],ink,"agave-leaf",rank)
        f.limb("blade-tip-"+str(i),tip,[(0,.003,.022,.78*w,3),(.43*b,edge,.016,.54*w,3),(.76*b,edge*.65,.011,.25*w,3),(b,0,.003,.003,2)],ink,"agave-leaf",rank+.02)
        if i in midribs:
            f.limb("central-keel-"+str(i),base,[(.05,.029,.006,.009,3),(.45*a,.046,.006,.009,3),(a,.025,.005,.006,3)],"mustard-flat","agave-leaf",rank+.03)
    f.limb("central-spear","spear",[(0,0,.051,.056,3),(.28,.007,.063,.065,3),(.75,.008,.038,.045,3),(1.15,0,.003,.003,2)],"mustard-flat","agave-leaf",5)
    ch=decisions(("Agave rosette with blue-green sword leaves and a gold central spear.","Agavenrosette mit blaugrünen Schwertblättern und goldenem Herzspeer."),("Two articulated blade halves meet at a broad shoulder and taper to a sharp tip.","Zwei bewegliche Blatthälften treffen an einer breiten Schulter zusammen und laufen spitz aus."),(f"{len(kept)} leaves and {len(midribs)} raised centre keels remain.",f"{len(kept)} Blätter und {len(midribs)} erhabene Mittelkiele bleiben sichtbar."),("Minute edge teeth and wax bloom are omitted.","Winzige Randzähne und Wachsbeschlag entfallen."))
    f.write(ch,ch,{"en":"Botanical rosette cut from teal and ochre print shapes.","de":"Botanische Rosette aus petrolfarbenen und ockerfarbenen Druckformen."} if s==50 else None)


if __name__=="__main__":
    rosette(50,list(range(1,29)),[1,3,5,7,9,11,13,16,19,21,24,27],.012)
    rosette(100,[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,19,20,21,24,26,28],[1,3,7,11,16,21],.013)
    rosette(200,[1,2,3,4,5,6,7,8,9,11,12,14,15,16,19,22,25],[3,7],.015)
    rosette(500,[1,2,3,4,6,7,8,11,12,15,16,19,22],[],.018)
