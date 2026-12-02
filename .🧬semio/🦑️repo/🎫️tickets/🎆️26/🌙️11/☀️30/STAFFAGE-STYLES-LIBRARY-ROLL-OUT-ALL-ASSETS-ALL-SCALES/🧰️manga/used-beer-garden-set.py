"""🖋️ Weathered spruce planks rest on hinged steel trestles beside one fresh bench top."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["spruce-weathered","spruce-fresh","steel-painted","steel-galvanised","steel-rusted","polyethylene-black"]
NOTES=text(*["Weathered spruce planks rest on hinged steel trestles beside one fresh bench top.","Verwitterte Fichtenbohlen liegen auf klappbaren Stahlböcken neben einer frischen Sitzbohle."])
DECISIONS=bilingual_decisions([["A scorched top, worn frame tips and separate braces.","Brandfleck, abgenutzte Füße und einzelne Streben."],["Plank joints and trestle lock braces.","Bohlenfugen und Verriegelungsstreben."],["Two long seats flank the folding table.","Zwei lange Sitze flankieren den Klapptisch."],["Benches and table remain separate folding pieces.","Bänke und Tisch bleiben getrennte Klappteile."]],["Weathered spruce planks rest on hinged steel trestles beside one fresh bench top.","Verwitterte Fichtenbohlen liegen auf klappbaren Stahlböcken neben einer frischen Sitzbohle."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all front-board bench-front W y/16 1 430,460,0,125,1100 430,490,0,125,1100
all rear-board bench-rear W y/16 0 -430,460,0,125,1100 -430,490,0,125,1100
50 scar table K z/2 0 128,769,316,005,002 119,770,549,003,001
50/100 burn table K y/2 0 -083,769,-265,017,008 -084,770,-266,016,008
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    count={"50":4,"100":3,"200":2,"500":1}[s];w=.5/count
    for j in range(count):
        x=-.25+w*(j+.5);k.loft(f"board-{j}","table","white","y",[(x,.738,0,w*.494,1.10),(x,.770,0,w*.494,1.10)],e=18,z=(1.101,x+w*.495,.771),material=M[0])
    for unit,x,w,zlen,h in (("table",0,.220,.80,.722),("bench-front",.43,.101,.850,.451),("bench-rear",-.43,.101,.850,.451)):
        for end,zsg in (("r",-1),("l",1)):
            z=zlen*zsg;b=unit+"-trestle-"+end
            for j,sg in enumerate((-1,1)):
                k.loft(f"{unit}-upright-{end}-{j}",b,"black","y",[(x+sg*w,.018,z,.012,.014),(x+sg*w*.97,.16,z,.012,.013),(x+sg*w*.77,h,z,.013,.015)],e=4,z=(z+.016,x+w+.014,h+.001),material=M[2])
            k.loft(f"{unit}-foot-{end}",b,"white","x",[(x-w-.015,.017,z,.017,.021),(x,.024 if unit=="table" and end=="l" else .017,z,.017,.021),(x+w+.015,.017,z,.017,.021)],e=4,z=(z+.022,x+w+.016,.043),material=M[2])
            k.loft(f"{unit}-rail-{end}",b,"black","x",[(x-w,h,z,.018,.018),(x+w,h,z,.018,.018)],e=4,z=(z+.019,x+w+.001,h+.019),material=M[2])
            k.loft(f"{unit}-stay-{end}",unit+"-brace-"+end,"black","y",[(x,h*.37,z,.008,.010),(x,h-.006,z-zsg*.237,.009,.012)],e=3,z=(max(z,z-zsg*.237)+.013,x+.010,h),material=M[3])
    if s=="50":
        k.loft("foot-wear","bench-rear-trestle-l","white","y",[(-.53,.022,.85,.013,.014),(-.53,.063,.85,.013,.014)],e=4,z=(.867,-.51,.065),material=M[4])
def draw(a,s):
    figure(Kit("used-beer-garden-set",a,None),s)
def model(m,s):
    figure(Kit("used-beer-garden-set",None,m),s)
