"""🖋️ Telescoping T-legs lift a laminated desktop, monitor and closed laptop as one assembly."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["steel-desk","particleboard-laminate","equipment-housing","display-glass"]
NOTES=text(*["Telescoping T-legs lift a laminated desktop, monitor and closed laptop as one assembly.","Teleskopierende T-Beine heben eine beschichtete Tischplatte mit Bildschirm und geschlossenem Laptop."])
DECISIONS=bilingual_decisions([["Three steel sleeves, controller buttons, display bezel and laptop hinge.","Drei Stahlhülsen, Bedientasten, Displayrahmen und Laptopgelenk."],["Column collars, monitor inset and control paddle.","Säulenmanschetten, Displayfläche und Bedientaster."],["Stepped legs, screen and closed laptop.","Gestufte Beine, Bildschirm und geschlossener Laptop."],["Two T-feet below a simple desktop and monitor.","Zwei T-Füße unter einfacher Tischplatte und Monitor."]],["Telescoping T-legs lift a laminated desktop, monitor and closed laptop as one assembly.","Teleskopierende T-Beine heben eine beschichtete Tischplatte mit Bildschirm und geschlossenem Laptop."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all worktop top W y/18 1 800,695,0,792,393 800,700,0,800,400 800,717,0,800,400 800,720,0,795,395
all rail top K y/12 0 800,656,0,575,029 800,687,0,575,029
all base-monitor top K y/4 2 600,721,173,141,086 600,734,173,133,081
all stand top W y/5 2 600,731,180,028,023 600,822,181,027,024 601,998,178,023,018
all housing screen-tilt K z/12 2 600,1001,160,301,177 600,1001,195,302,179 600,1001,205,296,172
all glass screen-tilt W z/12 3 600,1003,205,287,158 600,1003,207,287,158
all laptop top K y/9 2 1151,720,-068,161,105 1151,733,-068,161,105
50/100/200 lid top W y/9 2 1151,734,-068,157,100 1151,739,-068,155,098
50/100 control top K y/7 2 1434,672,-385,065,022 1434,693,-385,065,022
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    for tag,x in (("left",.250),("right",1.350)):
        f="foot-"+tag;a="stage-"+tag;b="column-"+tag
        k.loft("foot-"+tag,f,"white","z",[(x,.021,-.359,.029,.017),(x,.023,-.318,.042,.022),(x,.025,.296,.043,.025),(x,.023,.329,.032,.019)],e=6,z=(.331,x+.05,.052),material=M[0])
        k.loft("socket-"+tag,f,"black","y",[(x,.040,0,.048,.045),(x,.433,0,.048,.045)],e=9,z=(.047,x+.05,.433),material=M[0])
        k.loft("sleeve-"+tag,a,"white","y",[(x,.070,0,.042,.038),(x,.522,0,.042,.038)],e=9,z=(.049,x+.052,.524),material=M[0])
        k.loft("inner-"+tag,b,"white","y",[(x,.145,0,.034,.031),(x,.670,0,.034,.031)],e=8,z=(.051,x+.054,.672),material=M[0])
        k.loft("motor-"+tag,b,"black","y",[(x,.637,0,.085,.056),(x,.692,0,.086,.055)],e=8,z=(.060,x+.091,.696),material=M[2])
        if s!="500":
            k.loft("collar-"+tag,a,"black","y",[(x,.491,0,.045,.041),(x,.506,0,.045,.041)],e=8,z=(.053,x+.056,.526),material=M[0])
    if s=="50":
        for j in range(3):
            x=1.409+j*.024
            k.cone(f"button-{j}","top","white",(x,.681,-.407),(x+.012,.681,-.407),.003,.003,z=(.41,1.51,.696),material=M[2])
        k.cone("reflection","screen-tilt","black",(.355,.895,.208),(.594,1.139,.208),.002,.0008,z=(.206,.91,1.181),material=M[3],role="body")
        k.cone("hinge","top","black",(.999,.740,.026),(1.296,.740,.026),.003,.003,z=(.034,1.32,.741),material=M[2])
def draw(a,s):
    figure(Kit("height-adjustable-desk",a,None),s)
def model(m,s):
    figure(Kit("height-adjustable-desk",None,m),s)
