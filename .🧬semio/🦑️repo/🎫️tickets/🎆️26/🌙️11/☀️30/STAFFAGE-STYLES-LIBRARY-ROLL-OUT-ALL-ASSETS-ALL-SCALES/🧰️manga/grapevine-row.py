"""🖋️ Four knotted vines run along a wire trellis, with dark grape clusters hanging below the bright foliage."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["vine-leaf","vine-wood","grape-berry","pine-post","trellis-wire"]
NOTES=text(*["Four knotted vines run along a wire trellis, with dark grape clusters hanging below the bright foliage.","Vier knorrige Reben wachsen am Drahtspalier; dunkle Trauben hängen unter dem hellen Laub."])
DECISIONS=bilingual_decisions([["Posts, individual palmate leaves and berries.","Pfosten, einzelne handförmige Blätter und Beeren."],["Four notched grape clusters underneath the cordons.","Gekerbte Trauben unter den Kordonarmen."],["A continuous fringe of vine leaves.","Ein durchgehender Saum aus Weinblättern."],["The posts and four dark fruit clusters mark the row.","Pfosten und vier dunkle Fruchttrauben gliedern die Reihe."]],["Four knotted vines run along a wire trellis, with dark grape clusters hanging below the bright foliage.","Vier knorrige Reben wachsen am Drahtspalier; dunkle Trauben hängen unter dem hellen Laub."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all left post-l W y/8 3 -1950,0,0,50,50 -1950,1800,0,50,50
all right post-r W y/8 3 1950,0,0,50,50 1950,1800,0,50,50
all wire-low wires K x 4 -1950,820,-30,9,9 1950,820,-30,9,9
all wire-high wires K x 4 -1950,1560,-30,9,9 1950,1560,-30,9,9
50/100 middle wires K x 4 -1950,1170,-30,6,6 1950,1170,-30,6,6
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    for i,(x,peak,tilt) in enumerate(((-1.5,1.69,.035),(-.5,1.76,-.04),(.5,1.71,.025),(1.5,1.77,-.035)),1):
        bone=f"canopy-{i}"
        k.loft("trunk-"+str(i),f"trunk-{i}","black","y",[(x,0,0,.052,.044),(x+tilt,.45,0,.036,.032),(x-.035,.84,0,.033,.031)],e=1.86,z=0,material=M[1])
        k.loft("cordon-"+str(i),f"cordon-{i}","black","x",[(x-.45,.85,0,.032,.029),(x,.82,0,.037,.036),(x+.46,.88,.01,.024,.023)],e=1.88,z=.1,material=M[1])
        k.loft("rim-"+str(i),bone,"black","y",[(x-.03,.88,.03,.35,.14),(x,1.03,0,.47,.28),(x+.015,1.27,0,.47,.24)],e=2.5,z=(.28,x+.48,1.27),material=M[0])
        k.loft("leaves-"+str(i),bone,"white","y",[(x+.03,1.01,0,.38,.20),(x,1.21,-.03,.47,.237),(x+tilt,peak-.22,-.02,.42,.225),(x+tilt,peak,-.03,.16,.075)],e=1.8,z=(.30,x+.51,peak),material=M[0])
        for tag,u in (("a",-.28),("b",.22)) if s!="500" else (("a",-.28),):
            fruit=f"bunch-{i}{tag}";xx=x+u
            k.loft("grapes-"+fruit,fruit,"black","y",[(xx+.016,.49,.10,.018,.02),(xx,.59,.11,.056,.053),(xx-.012,.72,.10,.086,.079),(xx-.014,.81,.083,.061,.065)],e=1.86,z=(.31,xx+.1,.82),material=M[2])
            if s=="50":
                k.loft("berry-"+fruit,fruit,"white","y",[(xx-.036,.702,.174,.009,.007),(xx-.032,.714,.177,.014,.010),(xx-.029,.722,.173,.005,.006)],e=2,z=(.33,xx+.12,.83),material=M[2],role="texture")
        for j,u in enumerate((-.31,-.13,.09,.26) if s=="50" else (-.25,.18) if s=="100" else (.17,) if s=="200" else ()):
            xx=x+u
            k.loft(f"leaf-{i}-{j}",bone,"tone-light" if j%2 else "white","y",[(xx+.017,1.03,.19,.014,.015),(xx,1.17,.20,.108,.053),(xx-.029,1.30,.17,.137,.060),(xx-.061,1.41,.14,.026,.015)],e=1.35,z=(.32,xx+.18,1.42),material=M[0])
def draw(a,s):
    figure(Kit("grapevine-row",a,None),s)
def model(m,s):
    figure(Kit("grapevine-row",None,m),s)
