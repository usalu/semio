"""🖋️ A rolled H column retains its stiffened base and smaller pierced head plate."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel-painted', 'steel-rusted', 'softwood-weathered', 'polyester-sling']
NOTES=text(*["A rolled H column retains its stiffened base and smaller pierced head plate.","Ein H-Profil trägt seine ausgesteifte Fußplatte und die kleinere gelochte Kopfplatte."])
DECISIONS=bilingual_decisions([["Bolt stubs, web cleat and base gussets.","Bolzenreste, Stegblech und Fußrippen."],["Two flanges and a thinner web.","Zwei Flansche und schmaler Steg."],["Shorter head plate contrasts with the base.","Kleinere Kopfplatte hebt sich vom Fuß ab."],["Flanged column on two bearers.","Flanschstütze auf zwei Hölzern."]],["A rolled H column retains its stiffened base and smaller pierced head plate.","Ein H-Profil trägt seine ausgesteifte Fußplatte und die kleinere gelochte Kopfplatte."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all flange168 column W y/12 0 1803,160,0,1779,100 1803,176,0,1779,100
all flange352 column W y/12 0 1803,344,0,1779,100 1803,360,0,1779,100
all web column L y/12 0 1804,174,0,1780,5 1804,348,0,1780,5
all base base-plate D y/12 0 12.5,60,0,12.5,150 12.5,460,0,12.5,150
all head head-plate W y/12 0 3590,140,0,10,110 3590,380,0,10,110
all rib4 base-plate W x/8 0 23,261,-71,75,5 211,260,-71,9,5
50/100 nut100-4 base-plate K x/5 1 19,100,-71,16,16 45,100,-71,16,16
50/100 nut418-4 base-plate K x/5 1 19,418,-71,16,16 45,418,-71,16,16
all rib146 base-plate W x/8 0 23,261,71,75,5 211,260,71,9,5
50/100 nut100-146 base-plate K x/5 1 19,100,71,16,16 45,100,71,16,16
50/100 nut418-146 base-plate K x/5 1 19,418,71,16,16 45,418,71,16,16
all seata bearer-a L y/12 2 700,0,0,72,500 700,160,0,72,500
all seatb bearer-b L y/12 2 2900,0,0,72,500 2900,160,0,72,500
all cut-cleat column D y/12 1 2124.5,249,25.5,54.5,31.5 2124.5,312,25.5,54.5,31.5
all webbing sling K x/2 3 1670,372,0,9,9 2382,372,0,9,9
all wrap1 column K y/2 3 1670,159,-103,7,7 1670,369,-103,7,7
all wrap207 column K y/2 3 1670,159,103,7,7 1670,369,103,7,7
"""
def draw(a,s):
    plates(Kit("reclaimed-steel-column",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-steel-column",None,m),s,M,PLATES)
