"""🖋️ Two dark wing bars cross folded coverts beneath a pigeon’s rounded breast and small waxy cere."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["plumage","bare-skin","beak-keratin","cere-wax","eye-tissue","claw-horn","bone","remex"]
NOTES=text(*["Two dark wing bars cross folded coverts beneath a pigeon’s rounded breast and small waxy cere.","Zwei dunkle Flügelbinden liegen unter der runden Taubenbrust und der kleinen Wachshaut."])
DECISIONS=bilingual_decisions([["Double wing bars, small cere and individual toes.","Doppelte Flügelbinden, Wachshaut und einzelne Zehen."],["Two bars and five dark flight feathers.","Zwei Binden und fünf dunkle Schwungfedern."],["Three dark primary feathers and pale breast.","Drei dunkle Handschwingen und helle Brust."],["Two dark blades, breast and tail fan.","Zwei dunkle Federblätter, Brust und Schwanzfächer."]],["Two dark wing bars cross folded coverts beneath a pigeon’s rounded breast and small waxy cere.","Zwei dunkle Flügelbinden liegen unter der runden Taubenbrust und der kleinen Wachshaut."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all body trunk W x/1.82 0 -081,-024,0,016,019 -050,-012,0,031,034 -003,003,0,041,045 042,014,0,042,047 069,030,0,031,035 087,040,0,017,022
all chest neck-1 W x/1.74 0 046,029,0,032,035 069,045,0,031,031 084,064,0,023,024
all throat neck-2 K y/1.72 0 080,058,0,023,022 084,075,0,021,021 082,094,0,017,019
all neck neck-3 W y/1.74 0 083,088,0,017,018 087,104,0,020,020 097,116,0,016,017
all head head W x/1.76 0 076,108,0,012,014 088,112,0,019,020 104,111,0,020,019 119,107,0,014,015 124,103,0,009,010
all bill jaw K x/1.56 2 117,102,0,006,009 134,100,0,005,006 148,096,0,002,002
all cere head W x/1.68 3 114,107,0,005,009 123,107,0,006,010 132,104,0,003,006
all tail tail W x/1.55 0 -167,-043,0,003,017 -143,-043,0,006,024 -093,-034,0,009,025 -067,-026,0,009,017
all mantle humerus-% W x/1.68 0 -079,-025,028,006,005 -041,-011,033,016,010 008,002,033,023,013 041,018,028,020,012 060,023,022,009,008
all bar-a forearm-% K x/1.55 7 -068,-017,036,003,004 -037,-003,041,008,005 -019,008,039,004,004
50/100/200 bar-b forearm-% K x/1.55 7 -046,-018,038,003,004 -014,-004,042,007,005 005,007,041,003,003
all thigh thigh-% W y/1.7 0 035,-018,020,009,007 016,-007,020,012,009 001,002,020,012,010
all lower shank-% K y/1.72 1 014,-070,020,004,004 025,-047,020,005,004 035,-015,020,007,007
all ankle tarsus-% K y/1.7 1 019,-101,020,003,003 014,-069,020,004,004
all foot toes-% K x/1.58 1 008,-099,020,002,003 020,-100,020,004,005 044,-102,021,002,004
50/100 light-eye head K x/1.64 4 100,113,018,002,002 105,114,018,004,003 109,113,018,002,002
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    L=k.lift[1]
    for side,sg in (("n",-1),("f",1)):
        flights=[(1,-.078,-.027),(2,-.088,-.030),(3,-.097,-.031),(4,-.105,-.034),(5,-.113,-.035),(6,-.119,-.037),(7,-.126,-.039),(8,-.134,-.040),(9,-.142,-.041),(10,-.151,-.042)]
        keep={"50":range(1,11),"100":(1,3,5,8,10),"200":(1,5,10),"500":(3,10)}[s]
        for j,tx,ty in flights:
            if j not in keep:continue
            b=f"p{j}-{side}";x,y,z=k.frames[b]["o"];tz=(.031-j*.0013)*sg
            k.loft(f"flight-{j}-{side}",b,"black" if j%3 else "white","x",[(tx,L+ty,tz,.001,.002),(tx+.022,L+ty+.005,tz,.004,.006),(x-.014,L+y,z,.005,.006),(x,L+y,z,.002,.003)],e=1.57,z=(z+.004,x+.04,L+.04),material=M[7])
        if s in ("50","100"):
            for j,dz in enumerate((-.011,0,.012)):
                k.cone(f"toe-{side}-{j}","toes-"+side,"black",(.019,L-.099,.020*sg),(.043,L-.102,.020*sg+dz),.002,.0008,z=(.05,.15,.02),material=M[5])
def draw(a,s):
    figure(Kit("pigeon",a,None),s)
def model(m,s):
    figure(Kit("pigeon",None,m),s)
