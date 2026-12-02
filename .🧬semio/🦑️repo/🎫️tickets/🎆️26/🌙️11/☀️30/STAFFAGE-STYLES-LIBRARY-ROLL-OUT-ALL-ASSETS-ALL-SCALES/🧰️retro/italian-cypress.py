"""🌲 Tuscan cypress drawn as a narrow flame of upright overlapping sprays."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-21-study"
SLUG="italian-cypress"
SPIRES=[("1-1",.45,3.54,.52,.45,.51),("1-3",.54,3.49,-.50,-.49,.53),("1-4",.71,3.67,-.29,.62,.56),("2-1",2.68,5.83,.64,-.51,.59),("2-2",2.72,5.74,-.65,.43,.60),("2-4",2.60,5.83,.18,.74,.57),("3-1",4.69,8.06,.69,.34,.61),("3-2",4.95,7.99,-.67,-.38,.60),("3-4",4.81,8.09,.27,-.72,.59),("4-1",7.04,10.13,-.65,.43,.57),("4-2",7.10,10.12,.66,-.41,.56),("4-4",7.03,10.01,-.21,-.70,.57),("5-1",9.27,12.34,.59,.39,.52),("5-2",9.26,12.35,-.49,-.46,.53),("6-1",11.46,14.31,.45,-.35,.45),("6-3",11.68,14.22,-.43,.34,.46),("7-1",13.63,16.05,.29,.26,.35),("7-2",13.69,16.12,-.33,-.28,.34)]


def spire(s,visible,gilt):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.15,100:.126,200:.087,500:.059}[s])
    f.stack("fluted-foot","root-plate",[(0,0,.33,.32,3),(.30,0,.22,.21,3)],"brown-black","cypress-bark",1)
    f.stack("trunk","trunk-1",[(.24,0,.222,.21,3),(1.60,0,.176,.161,3),(4.5,0,.139,.129,3)],"burnt-orange-flat","cypress-bark",1.3)
    for k,b,stations in [("base","trunk-1",[(.58,.04,.32,.34,3),(1.36,-.01,.71,.70,3),(3.25,.04,1.04,1.03,3),(4.65,.00,1.12,1.10,3)]),("middle","trunk-2",[(4.39,.01,1.12,1.10,3),(6.51,.025,1.22,1.19,3),(9.17,.02,1.10,1.11,3)]),("upper","trunk-3",[(8.85,.02,1.1,1.12,3),(11.05,.03,.95,.97,3),(13.65,-.005,.69,.71,3)]),("tip","leader",[(13.39,0,.71,.72,3),(15.11,.02,.56,.58,3),(16.63,.045,.36,.33,3),(17.65,.035,.15,.13,3),(18,.01,.021,.021,3)])]:
        f.stack("needle-mass-"+k,b,stations,"teal-flat","cypress-foliage-shade",2)
    for j in visible:
        tag,lo,hi,x,z,w=SPIRES[j];r=int(tag[0]);bone=("trunk-1" if r<=2 else "trunk-2" if r<=4 else "trunk-3" if r<=6 else "leader") if s==500 else "spray-"+tag
        f.stack("upturned-spray-"+tag,bone,[(lo+.14,x*.57,w*.40,w*.41,3),(lo+.74,x*.86,w*.90,w*.85,3),(lo+1.50,x,w,w*.96,3),(hi-.48,x*.94,w*.49,w*.48,3),(hi,x*.81,w*.06,w*.065,3)],"mustard-flat" if j in gilt else "teal-flat","cypress-foliage-sun",2.22+j*.023,zc=z)
    ch=decisions(("Pencil cypress with ochre flames in dark teal foliage.","Säulenzypresse mit ockerfarbenen Flammen im dunklen Petrol."),("Four tapering crown sections carry ascending sprays.","Vier verjüngte Kronenabschnitte tragen aufwärts gerichtete Triebe."),(f"{len(visible)} sprays with {len(gilt)} ochre tips.",f"{len(visible)} Triebe mit {len(gilt)} ockerfarbenen Spitzen."),("Individual scale needles are omitted.","Einzelne Schuppennadeln entfallen."))
    f.write(ch,ch,{"en":"Tall Tuscan cypress in overlapping upward flames.","de":"Hohe toskanische Zypresse aus aufstrebenden Flammen."} if s==50 else None)


if __name__=="__main__":
    spire(50,list(range(18)),[0,2,4,6,9,12,15,16])
    spire(100,[0,1,3,4,6,7,8,9,10,12,13,14,16,17],[0,4,6,9,12,16])
    spire(200,[0,1,3,6,7,9,11,12,15,16],[0,6,9,15])
    spire(500,[1,3,6,9,13,16],[3,9])
