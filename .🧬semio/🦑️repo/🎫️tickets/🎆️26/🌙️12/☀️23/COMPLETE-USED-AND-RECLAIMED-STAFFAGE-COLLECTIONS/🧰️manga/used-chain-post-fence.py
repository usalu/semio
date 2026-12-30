"""⛓️ Four slim turned cast-iron posts, black with a white neck and a white plinth ring, carry three swags of chain: two of black links and the bright replacement between them in white; two posts lean, the first has lost its ball."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-chain-post-fence"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-23"
M=["cast-iron","chain-old","chain-galv","concrete"]
NOTES=text("Four slim turned cast-iron posts, black with a white neck and a white plinth ring, carry three swags of chain: two of black links and the bright replacement between them in white; two posts lean, the first has lost its ball.","Vier schlanke gedrechselte Gusseisenpfosten, schwarz mit weißem Hals und weißem Sockelring, tragen drei Kettenbögen: zwei aus schwarzen Gliedern und dazwischen der helle Ersatz in Weiß; zwei Pfosten neigen sich, der erste hat seine Kugel verloren.")
DECISIONS=bilingual_decisions([["Black stepped plinth with a white ring, black tapered shaft with one white glint, black collar, white neck with two black eye bars and dark rust runs, black ball with a toned lichen spot, a ragged stub on the first post; every link one flat oval, turn by turn on edge and on face, black on the old chains and white on the replaced one; white buried footings with a dark moss top, white mower scuffs on two plinths.","Schwarzer gestufter Sockel mit weißem Ring, schwarzer verjüngter Schaft mit einem weißen Glanzstrich, schwarzer Bund, weißer Hals mit zwei schwarzen Ösenstegen und dunklen Rostläufern, schwarze Kugel mit getöntem Flechtenfleck, ein gezackter Stumpf am ersten Pfosten; jedes Glied ein flaches Oval, abwechselnd hochkant und flach, schwarz an den alten Ketten und weiß an der ersetzten; weiße eingegrabene Fundamente mit dunkler Moosdecke, weiße Mäherschrammen an zwei Sockeln."],["Plinth, shaft with glint, collar, white neck with eye bars, ball or stub; the chains as beads of one round piece per bone, black, the replaced one white; white footings with moss top.","Sockel, Schaft mit Glanzstrich, Bund, weißer Hals mit Ösenstegen, Kugel oder Stumpf; die Ketten als Perlen aus einem runden Stück je Knochen, schwarz, die ersetzte weiß; weiße Fundamente mit Moosdecke."],["Posts as black strokes with plinth and ball, the chains as black bead lines with the white one between, white footings.","Pfosten als schwarze Striche mit Sockel und Kugel, die Ketten als schwarze Perlenlinien mit der weißen dazwischen, weiße Fundamente."],["A sign: four black tapered strokes with three balls on white blocks, three black sagging lines.","Ein Zeichen: vier schwarze verjüngte Striche mit drei Kugeln auf weißen Klötzen, drei schwarze durchhängende Linien."]],["True 0.9 m posts 1.7 m apart on 0.5 m deep footings, eyes at 0.7 m, three swags of different depth; posts 2 and 4 lean 2 and 3.5 degrees.","Wahre 0,9-m-Pfosten im Abstand von 1,7 m auf 0,5 m tiefen Fundamenten, Ösen auf 0,7 m, drei verschieden tiefe Bögen; Pfosten 2 und 4 neigen sich 2 und 3,5 Grad."],["The root inside the footing, the open eye rings (drawn as bars), the hole of each link, the fine turnings of the plinth; flaking paint.","Die Wurzel im Fundament, die offenen Ösenringe (als Stege gezeichnet), das Loch jedes Glieds, die feinen Drehprofile des Sockels; abblätternder Lack."])
VOLUME_DECISIONS=DECISIONS
BALL=((1.29,0.028),(1.305,0.03),(1.32,0.044),(1.342,0.05),(1.365,0.044),(1.385,0.026),(1.4,0.008))
POST={
"50":(("plinth-base","K",0,((0.5,0.075),(0.525,0.075))),("plinth-drum","K",0,((0.525,0.066),(0.605,0.066))),("plinth-ring","W",0,((0.605,0.07),(0.635,0.07))),("plinth-top","K",0,((0.635,0.052),(0.66,0.044))),("shaft","K",0,((0.66,0.042),(1.12,0.034))),("collar","K",0,((1.12,0.046),(1.14,0.046))),("neck","W",0,((1.14,0.04),(1.26,0.04))),("cap","K",0,((1.26,0.04),(1.29,0.028)))),
"100":(("plinth","K",0,((0.5,0.075),(0.62,0.066))),("plinth-top","K",0,((0.62,0.066),(0.66,0.044))),("shaft","K",0,((0.66,0.042),(1.12,0.034))),("collar","K",0,((1.12,0.046),(1.14,0.046))),("neck","W",0,((1.14,0.04),(1.26,0.04))),("cap","K",0,((1.26,0.04),(1.29,0.028)))),
"200":(("plinth","K",0,((0.5,0.075),(0.63,0.066))),("shaft","K",0,((0.63,0.042),(1.29,0.03)))),
"500":(("shaft","K",0,((0.5,0.075),(1.29,0.034))),)}
LINKS=(0.124,)+(0.13,)*11+(0.059,)
def part(k,id,bone,ink,slot,sections,exp=2,role="body"):
    """🪜️ A turned or boxed part typed in the frame of its bone: sections `(up the bone, towards -x, left, half, half)` in metres."""
    world=[k.W(bone,(u,v+a*hv,w+b*hw)) for u,v,w,hv,hw in sections for a in (-1,1) for b in (-1,1)]
    k.limb(id,bone,SWATCH[ink],sections,e=exp,z=(max(-p[2] for p in world),max(p[0] for p in world),max(p[1] for p in world)),material=M[slot],role=role)
def rod(k,id,bone,ink,slot,a,b,r,t=None,role="body"):
    """🥢️ A round piece or a tapered stroke between two points in the frame of its bone."""
    t=r if t is None else t
    wa,wb=k.W(bone,a),k.W(bone,b)
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-wa[2],t-wb[2]),max(wa[0]+r,wb[0]+t),max(wa[1]+r,wb[1]+t)),role=role,local=True,material=M[slot])
def post(k,s,n):
    bone=f"post-{n}"
    fine=s in ("50","100")
    part(k,f"footing-{n}",bone,"W",3,((0,0,0,0.15,0.15),(0.5,0,0,0.15,0.15)),exp=12)
    if fine:
        part(k,f"moss-{n}",bone,"D",3,((0.4995,0.015,-0.01,0.12,0.13),(0.503,0.015,-0.01,0.12,0.13)),exp=12,role="texture")
    for name,ink,slot,rows in POST[s]:
        part(k,f"{name}-{n}",bone,ink,slot,[(u,0,0,r,r) for u,r in rows])
    if n>1:
        part(k,f"ball-{n}",bone,"K",0,[(u,0,0,r,r) for u,r in (BALL if s!="500" else ((1.29,0.03),(1.342,0.05),(1.4,0.01)))])
    elif fine:
        part(k,"stub-1",bone,"K",0,((1.29,0,0,0.028,0.028),(1.3,0,0,0.024,0.024)))
        rod(k,"stub-1-spike-a",bone,"K",0,(1.298,0.012,0),(1.324,0.02,0),0.009,0.0)
        if s=="50":
            rod(k,"stub-1-spike-b",bone,"K",0,(1.298,-0.01,0.008),(1.314,-0.015,0.01),0.007,0.0)
    if fine:
        for side,sign in (("a",1),("b",-1)):
            rod(k,f"eye-{n}-{side}",bone,"K",1,(1.2,sign*0.036,0),(1.2,sign*0.078,0),0.012)
        peak=0.005 if s=="50" else 0.01
        rod(k,f"glint-{n}",bone,"W",0,(1.05,0.018,-0.0313),(0.75,0.02,-0.0372),peak,0.0,role="texture")
    if s=="50":
        for side,sign in (("a",1),("b",-1)):
            rod(k,f"rust-run-{n}-{side}",bone,"D",0,(1.19,sign*0.03,-0.0275),(1.145,sign*0.032,-0.025),0.005,0.0,role="texture")
        if n>1:
            rod(k,f"lichen-{n}",bone,"L",0,(1.378,0.012,-0.031),(1.352,0.03,-0.036),0.012,0.008,role="texture")
        if n in (1,3):
            rod(k,f"scuff-{n}-a",bone,"W",0,(0.54,0.03,-0.06),(0.585,0.0,-0.067),0.004,0.0,role="texture")
            rod(k,f"scuff-{n}-b",bone,"W",0,(0.535,0.0,-0.067),(0.575,-0.028,-0.062),0.004,0.0,role="texture")
def chain(k,s,c):
    ink,slot=("W",2) if c==2 and s!="500" else ("K",2 if c==2 else 1)
    for i,length in enumerate(LINKS):
        bone=f"chain-{c}-{i+1:02d}"
        if s!="50":
            rod(k,f"chain-rod-{c}-{i+1:02d}",bone,ink,slot,(0,0,0),(length,0,0),0.019)
            continue
        spans=((0.0,length),) if i==12 else ((0.0,length/2+0.004),(length/2-0.004,length))
        for j,(a,b) in enumerate(spans):
            thin,wide=(0.005,0.019) if j==0 else (0.019,0.005)
            part(k,f"link-{c}-{2*i+j+1:02d}",bone,ink,slot,((a,0,0,thin*0.5,wide*0.5),(a+0.012,0,0,thin,wide),(b-0.012,0,0,thin,wide),(b,0,0,thin*0.5,wide*0.5)))
def figure(k,s):
    for n in (1,2,3,4):
        post(k,s,n)
    for c in (1,2,3):
        chain(k,s,c)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
