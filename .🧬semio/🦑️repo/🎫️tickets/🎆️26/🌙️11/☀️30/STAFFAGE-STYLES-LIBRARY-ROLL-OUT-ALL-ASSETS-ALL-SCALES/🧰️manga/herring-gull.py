"""🖋️ Pale mantle, black-tipped primaries and a hooked beak form the standing herring gull."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["plumage","wing-feathers","bill-keratin","scaled-skin","eye-tissue","bone"]
NOTES=text(*["Pale mantle, black-tipped primaries and a hooked beak form the standing herring gull.","Heller Mantel, schwarzspitzige Handschwingen und ein Hakenschnabel formen die stehende Silbermöwe."])
DECISIONS=bilingual_decisions([["Articulated primaries with pale mirrors and webbed toes.","Gegliederte Handschwingen mit hellen Spiegeln und Schwimmzehen."],["Six dark-tipped primaries in each folded wing.","Sechs schwarzspitzige Handschwingen je angelegtem Flügel."],["Four major finger feathers and two-tone bill.","Vier große Fingerfedern und zweifarbiger Schnabel."],["Three dark wing fingers, white breast and head.","Drei dunkle Flügelfinger, weiße Brust und Kopf."]],["Pale mantle, black-tipped primaries and a hooked beak form the standing herring gull.","Heller Mantel, schwarzspitzige Handschwingen und ein Hakenschnabel formen die stehende Silbermöwe."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all body trunk W x/1.76 0 -115,013,0,023,025 -067,013,0,049,043 000,-002,0,057,052 074,-009,0,056,054 119,002,0,043,045 152,021,0,029,032
all tail tail W x/1.65 0 -318,030,0,003,016 -295,032,0,006,028 -174,029,0,012,033 -065,020,0,015,021
all neck-a neck-1 W x/1.70 0 088,004,0,039,038 126,017,0,041,035 175,041,0,032,028
all neck-b neck-2 W y/1.77 0 163,023,0,026,029 173,059,0,034,031 187,090,0,028,026
all head head W x/1.78 0 160,083,0,025,024 178,091,0,034,031 200,094,0,031,030 223,089,0,022,023
all bill head W x/1.58 2 212,089,0,013,019 247,085,0,011,016 277,082,0,009,012 295,076,0,003,003
50/100/200 hook head K x/1.62 2 272,077,0,005,009 285,078,0,008,010 298,073,0,002,002
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    L=k.lift[1]
    for tag,sg in (("n",-1),("f",1)):
        z=.042*sg;b="humerus-"+tag
        k.loft("mantle-"+tag,b,"white","x",[(-.119,L+.025,z,.009,.006),(-.068,L+.029,z,.021,.015),(.012,L+.018,z,.034,.016),(.081,L+.013,z,.028,.012),(.108,L+.007,z,.018,.009)],e=1.63,z=(z+.02,.11,L+.07),material=M[1])
        k.limb("upper-"+tag,b,"white",[(0,0,0,.020,.014),(.063,0,0,.032,.013),(.135,0,0,.022,.010)],e=1.68,z=(z+.023,.12,L+.068),material=M[1])
        k.limb("forewing-"+tag,"forearm-"+tag,"white",[(0,0,0,.024,.012),(.077,0,0,.041,.013),(.150,0,0,.027,.009)],e=1.59,z=(z+.018,.115,L+.071),material=M[1])
        flights=[(1,-.114,.011),(2,-.134,.014),(3,-.153,.017),(4,-.17,.019),(5,-.192,.020),(6,-.211,.022),(7,-.230,.024),(8,-.250,.025),(9,-.269,.027),(10,-.287,.030)]
        keep={"50":range(1,11),"100":(1,3,5,7,9,10),"200":(1,4,7,10),"500":(1,5,10)}[s]
        for j,tx,ty in flights:
            if j not in keep:continue
            f=f"p{j}-{tag}";x,y,z0=k.frames[f]["o"];tz=(.042-.0016*j)*sg
            k.loft(f"primary-{tag}-{j}",f,"black","x",[(tx,L+ty,tz,.002,.003),(tx+.035,L+ty+.002,tz,.005,.009),(x-.025,L+y+.009,z0,.007,.010),(x,L+y,z0,.003,.006)],e=1.53,z=(z0+.014,x+.01,L+.047),material=M[1])
            if s=="50" and j>6:k.cone(f"mirror-{tag}-{j}",f,"white",(tx+.012,L+ty+.006,tz),(tx+.023,L+ty+.007,tz),.003,.002,z=(.062,.121,L+.071),material=M[1])
        for name,h,r,t in [("thigh",.059,.012,.007),("shank",.106,.008,.005),("tarsus",.075,.005,.004)]:
            k.limb(name+"-"+tag,name+"-"+tag,"black",[(0,0,0,r,r),(h,0,0,t,t)],e=1.74,z=(sg*.025,.06,L),material=M[3])
        b="foot-"+tag;x,y,z0=k.frames[b]["o"]
        k.loft("web-"+tag,b,"black","x",[(x-.009,L-.178,z0,.006,.005),(x+.013,L-.185,z0,.007,.012),(x+.038,L-.189,z0,.004,.014)],e=1.55,z=(z0+.015,x+.05,.03),material=M[3])
        if s!="500":k.cone("eye-"+tag,"head","black",(.200,L+.100,.027*sg),(.206,L+.101,.027*sg),.005,.004,z=(.08,.31,L+.13),material=M[4])
def draw(a,s):
    figure(Kit("herring-gull",a,None),s)
def model(m,s):
    figure(Kit("herring-gull",None,m),s)
