"""🖋️ A rosette of broad folded blades rises around the pale central spear."""
import os,sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["A rosette of broad folded blades rises around the pale central spear.","Eine Rosette aus breiten gefalteten Blättern umfasst den hellen Mittelspeer."])
DECISIONS=bilingual_decisions([["Ridged leaves and triangular ink tips.","Gerippte Blätter mit dreieckigen Tintenspitzen."],["A ring of long outer blades around the upright leaves.","Ein Ring langer Außenblätter um die aufrechten Blätter."],["A reduced fan of broad blades.","Ein reduzierter Fächer breiter Blätter."],["Bold outer points and a central spear.","Kräftige Außenspitzen und ein Mittelspeer."]],["A rosette of broad folded blades rises around the pale central spear.","Eine Rosette aus breiten gefalteten Blättern umfasst den hellen Mittelspeer."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
def figure(k,s):
    profile(k,"foot","caudex","K","y","agave-caudex","0,-20,0,85,78 0,85,0,118,101 0,245,0,77,71",exp=2)
    profile(k,"spear","spear","W","y","agave-leaf","0,240,0,56,62 0,888,0,59,48 4,1322,1,24,17 0,1450,0,1,1",exp=1.3)
    leaves={
        "50": [(1,.59,.62,.126),(2,.58,.67,.129),(3,.56,.63,.117),(4,.57,.61,.12),(5,.59,.62,.118),(6,.60,.63,.12),(7,.58,.62,.111),(8,.57,.58,.119),(9,.58,.59,.113),(10,.56,.59,.111),(11,.58,.56,.111),(12,.58,.54,.116),(13,.56,.55,.105),(14,.56,.54,.108),(15,.55,.56,.104),(16,.55,.54,.104),(17,.54,.49,.103),(18,.53,.49,.10),(19,.53,.48,.095),(20,.52,.45,.096),(23,.5,.43,.09),(24,.50,.44,.09),(27,.47,.42,.089)],
        "100":[(1,.59,.62,.126),(2,.59,.66,.129),(3,.58,.63,.117),(4,.58,.62,.12),(5,.59,.62,.12),(6,.59,.63,.121),(7,.58,.62,.113),(8,.57,.58,.12),(11,.58,.56,.111),(12,.58,.54,.116),(14,.56,.54,.112),(16,.56,.54,.108),(18,.54,.49,.105),(23,.51,.43,.10)],
        "200":[(1,.6,.62,.128),(2,.6,.66,.13),(3,.58,.64,.12),(4,.58,.62,.122),(5,.60,.62,.122),(6,.60,.63,.124),(8,.58,.58,.122),(12,.59,.54,.12),(16,.56,.54,.11)],
        "500":[(1,.60,.62,.13),(2,.60,.66,.13),(3,.58,.64,.119),(4,.59,.62,.123),(5,.6,.62,.124),(6,.60,.63,.125),(8,.58,.58,.122),(12,.59,.54,.12)]}
    for i,base,length,width in leaves[s]:
        a=f"leaf-{i:02d}-a";b=f"leaf-{i:02d}-b"
        tint="black" if i in (2,7,10,15,19,24) else "tone-light" if i in (4,6,9,16,23) else "white"
        k.limb(f"blade-{i}",a,tint,[(0,0,0,.025,width*.49),(.22,.012,0,.046,width),(base,0,0,.031,width*.84)],e=1.18,z=(i*.001,i*.001,base),material="agave-leaf")
        k.limb(f"point-{i}",b,tint,[(0,0,0,.031,width*.84),(length*.50,.006,0,.018,width*.54),(length,0,0,.001,.001)],e=1.15,z=(i*.001,i*.001,length),material="agave-leaf")
        if s=="50" and tint!="black":
            k.limb(f"keel-{i}",b,"black",[(.018,.032,0,.004,.008),(length*.80,.009,0,.001,.001)],e=1,z=2,role="texture",material="agave-leaf")
def draw(a,s):
    figure(Kit("agave",a,None),s)
def model(m,s):
    figure(Kit("agave",None,m),s)
