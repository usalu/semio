"""🖋️ A low silver-leaf cushion supports upright and splayed flower spikes on fine stems."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["lavender-leaf","lavender-flower","lavender-bark","lavender-wood"]
NOTES=text(*["A low silver-leaf cushion supports upright and splayed flower spikes on fine stems.","Ein niedriges silbriges Blattpolster trägt aufrechte und auswärts geneigte Blütenähren auf feinen Stielen."])
DECISIONS=bilingual_decisions([["Separate spike whorls rise above narrow leaf tufts.","Einzelne Blütenquirle ragen über schmale Blattschöpfe."],["Grouped florets on bent stems.","Gruppierte Blüten an gebogenen Stielen."],["The spike silhouette rises from a dark low cushion.","Die Ährensilhouette steigt aus einem dunklen Blattpolster."],["A digital model retains five groups of spikes.","Das digitale Modell behält fünf Ährengruppen."]],["A low silver-leaf cushion supports upright and splayed flower spikes on fine stems.","Ein niedriges silbriges Blattpolster trägt aufrechte und auswärts geneigte Blütenähren auf feinen Stielen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all stool root-crown K y/2 2 0,0,0,66,59 0,64,0,109,89
all underside cushion-centre K y/2 0 0,45,0,160,150 0,138,0,320,300 0,207,0,290,270
all cushion cushion-centre W y/1.94 0 -12,124,-10,260,240 -9,199,-7,320,299 -16,267,-12,230,220 -22,319,-10,96,105
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    tufts=[("front",.212,.003,.184,.146),("back",-.217,-.004,.182,.148),("left",.004,.204,.155,.175),("right",-.004,-.204,.151,.175)]
    for tag,x,z,rx,rz in tufts:
        b="cushion-"+tag
        k.loft("leaves-"+tag,b,"white" if tag in ("front","left") else "black","y",[(x*.76,.096,z*.77,rx*.62,rz*.62),(x,.181,z,rx,rz),(x*.95,.235,z*.95,.78*rx,.77*rz),(x*.82,.294,z*.83,.29*rx,.31*rz)],e=1.77,z=(z+rz,x+rx,.30),material=M[0])
    spikes=[("front",.16,.01,.28,.05,.535),("front",.20,-.06,.36,-.09,.49),("front",.20,.06,.37,.11,.47),("back",-.17,0,-.28,-.04,.55),("back",-.19,-.07,-.37,-.10,.486),("back",-.19,.06,-.34,.12,.51),("left",.02,.16,.07,.29,.546),("left",-.05,.18,-.11,.34,.49),("right",0,-.17,-.05,-.28,.53),("right",.07,-.18,.12,-.33,.492),("centre",0,0,.012,.014,.600),("centre",.04,-.03,.10,-.06,.576),("centre",-.04,.04,-.09,.09,.561)]
    keep={"50":range(13),"100":(0,1,3,4,6,7,8,9,10,11,12),"200":(0,1,3,4,6,8,10,11),"500":(0,3,6,8,10)}
    for j in keep[s]:
        tag,x,z,xx,zz,h=spikes[j];b="spikes-"+tag
        k.cone("stalk-"+str(j),b,"black",(x,.235,z),(xx,h-.061,zz),.007,.004,z=(zz+.009,xx+.009,h-.061),role="body",material=M[3])
        levels={"50":[(-.096,.008),(-.081,.020),(-.067,.012),(-.055,.019),(-.043,.010),(-.032,.017),(-.019,.009),(0,.003)],"100":[(-.096,.008),(-.077,.020),(-.059,.013),(-.043,.019),(-.022,.013),(0,.003)],"200":[(-.096,.009),(-.071,.021),(-.041,.019),(0,.004)],"500":[(-.096,.01),(-.070,.022),(-.040,.020),(0,.004)]}
        k.loft("spike-"+str(j),b,"black" if j%3!=1 else "tone-light","y",[(xx+dt*.19,h+dt,zz+dt*.07,r,r*.79) for dt,r in levels[s]],e=1.68,z=(zz+.03,xx+.03,h),material=M[1])
def draw(a,s):
    figure(Kit("lavender-bush",a,None),s)
def model(m,s):
    figure(Kit("lavender-bush",None,m),s)
