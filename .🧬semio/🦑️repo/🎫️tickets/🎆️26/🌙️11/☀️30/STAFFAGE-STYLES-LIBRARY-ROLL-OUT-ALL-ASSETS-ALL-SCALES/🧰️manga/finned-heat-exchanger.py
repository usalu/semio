"""🖋️ Two rows of copper hairpins traverse a thin, flanged fin pack."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['aluminium-fin', 'copper', 'galvanised-steel']
NOTES=text(*["Two rows of copper hairpins traverse a thin, flanged fin pack.","Zwei Kupferrohrreihen durchziehen ein flaches Lamellenpaket mit Flanschen."])
DECISIONS=bilingual_decisions([["Hairpin bends and fin edges","Haarnadelbögen und Lamellenkanten"],["Header stubs and stacked fins","Sammlerstutzen und Lamellen"],["Framed tube coil","Gerahmtes Rohrregister"],["Coil envelope and headers","Paketkontur und Sammler"]],["Two rows of copper hairpins traverse a thin, flanged fin pack.","Zwei Kupferrohrreihen durchziehen ein flaches Lamellenpaket mit Flanschen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all flange-0 frame W y/12 2 0,0,0,50,206 0,17,0,50,206
all flange-1 frame W y/12 2 0,503,0,50,206 0,520,0,50,206
all upright-0 frame L y/12 2 0,13,-203,43,4 0,507,-203,43,4
all upright-406 frame L y/12 2 0,13,203,43,4 0,507,203,43,4
all fin-0 fins L y/12 0 0,21,-194,32,1 0,498,-194,32,1
50 fin-1 fins L y/12 0 0,21,-180,32,1 0,498,-180,32,1
50 fin-2 fins L y/12 0 0,21,-166,32,1 0,498,-166,32,1
all fin-3 fins L y/12 0 0,21,-152,32,1 0,498,-152,32,1
50 fin-4 fins L y/12 0 0,21,-138,32,1 0,498,-138,32,1
50 fin-5 fins L y/12 0 0,21,-124,32,1 0,498,-124,32,1
all fin-6 fins L y/12 0 0,21,-110,32,1 0,498,-110,32,1
50 fin-7 fins L y/12 0 0,21,-96,32,1 0,498,-96,32,1
50 fin-8 fins L y/12 0 0,21,-82,32,1 0,498,-82,32,1
all fin-9 fins L y/12 0 0,21,-68,32,1 0,498,-68,32,1
50 fin-10 fins L y/12 0 0,21,-54,32,1 0,498,-54,32,1
50 fin-11 fins L y/12 0 0,21,-40,32,1 0,498,-40,32,1
all fin-12 fins L y/12 0 0,21,-26,32,1 0,498,-26,32,1
50 fin-13 fins L y/12 0 0,21,-12,32,1 0,498,-12,32,1
50 fin-14 fins L y/12 0 0,21,2,32,1 0,498,2,32,1
all fin-15 fins L y/12 0 0,21,16,32,1 0,498,16,32,1
50 fin-16 fins L y/12 0 0,21,30,32,1 0,498,30,32,1
50 fin-17 fins L y/12 0 0,21,44,32,1 0,498,44,32,1
all fin-18 fins L y/12 0 0,21,58,32,1 0,498,58,32,1
50 fin-19 fins L y/12 0 0,21,72,32,1 0,498,72,32,1
50 fin-20 fins L y/12 0 0,21,86,32,1 0,498,86,32,1
all fin-21 fins L y/12 0 0,21,100,32,1 0,498,100,32,1
50 fin-22 fins L y/12 0 0,21,114,32,1 0,498,114,32,1
50 fin-23 fins L y/12 0 0,21,128,32,1 0,498,128,32,1
all fin-24 fins L y/12 0 0,21,142,32,1 0,498,142,32,1
50 fin-25 fins L y/12 0 0,21,156,32,1 0,498,156,32,1
50 fin-26 fins L y/12 0 0,21,170,32,1 0,498,170,32,1
all fin-27 fins L y/12 0 0,21,184,32,1 0,498,184,32,1
50 fin-28 fins L y/12 0 0,21,198,32,1 0,498,198,32,1
all tube-00 tubes D z/2 1 -17,39,-218,5,5 -17,39,222,5,5
all tube-02 tubes D z/2 1 17,39,-218,5,5 17,39,222,5,5
all hairpin-0 tubes W z/2 1 0,39,-237,5,5 -17,39,-218,5,5
all bend-0 tubes W z/2 1 0,39,-237,5,5 17,39,-218,5,5
all tube-10 tubes D z/2 1 -17,79,-218,5,5 -17,79,222,5,5
all tube-12 tubes D z/2 1 17,79,-218,5,5 17,79,222,5,5
all hairpin-1 tubes W z/2 1 0,79,-237,5,5 -17,79,-218,5,5
all bend-1 tubes W z/2 1 0,79,-237,5,5 17,79,-218,5,5
all tube-20 tubes D z/2 1 -17,119,-218,5,5 -17,119,222,5,5
all tube-22 tubes D z/2 1 17,119,-218,5,5 17,119,222,5,5
all hairpin-2 tubes W z/2 1 0,119,-237,5,5 -17,119,-218,5,5
all bend-2 tubes W z/2 1 0,119,-237,5,5 17,119,-218,5,5
all tube-30 tubes D z/2 1 -17,159,-218,5,5 -17,159,222,5,5
all tube-32 tubes D z/2 1 17,159,-218,5,5 17,159,222,5,5
all hairpin-3 tubes W z/2 1 0,159,-237,5,5 -17,159,-218,5,5
all bend-3 tubes W z/2 1 0,159,-237,5,5 17,159,-218,5,5
all tube-40 tubes D z/2 1 -17,199,-218,5,5 -17,199,222,5,5
all tube-42 tubes D z/2 1 17,199,-218,5,5 17,199,222,5,5
all hairpin-4 tubes W z/2 1 0,199,-237,5,5 -17,199,-218,5,5
all bend-4 tubes W z/2 1 0,199,-237,5,5 17,199,-218,5,5
all tube-50 tubes D z/2 1 -17,239,-218,5,5 -17,239,222,5,5
all tube-52 tubes D z/2 1 17,239,-218,5,5 17,239,222,5,5
all hairpin-5 tubes W z/2 1 0,239,-237,5,5 -17,239,-218,5,5
all bend-5 tubes W z/2 1 0,239,-237,5,5 17,239,-218,5,5
all tube-60 tubes D z/2 1 -17,279,-218,5,5 -17,279,222,5,5
all tube-62 tubes D z/2 1 17,279,-218,5,5 17,279,222,5,5
all hairpin-6 tubes W z/2 1 0,279,-237,5,5 -17,279,-218,5,5
all bend-6 tubes W z/2 1 0,279,-237,5,5 17,279,-218,5,5
all tube-70 tubes D z/2 1 -17,319,-218,5,5 -17,319,222,5,5
all tube-72 tubes D z/2 1 17,319,-218,5,5 17,319,222,5,5
all hairpin-7 tubes W z/2 1 0,319,-237,5,5 -17,319,-218,5,5
all bend-7 tubes W z/2 1 0,319,-237,5,5 17,319,-218,5,5
all tube-80 tubes D z/2 1 -17,359,-218,5,5 -17,359,222,5,5
all tube-82 tubes D z/2 1 17,359,-218,5,5 17,359,222,5,5
all hairpin-8 tubes W z/2 1 0,359,-237,5,5 -17,359,-218,5,5
all bend-8 tubes W z/2 1 0,359,-237,5,5 17,359,-218,5,5
all tube-90 tubes D z/2 1 -17,399,-218,5,5 -17,399,222,5,5
all tube-92 tubes D z/2 1 17,399,-218,5,5 17,399,222,5,5
all hairpin-9 tubes W z/2 1 0,399,-237,5,5 -17,399,-218,5,5
all bend-9 tubes W z/2 1 0,399,-237,5,5 17,399,-218,5,5
all tube-100 tubes D z/2 1 -17,439,-218,5,5 -17,439,222,5,5
all tube-102 tubes D z/2 1 17,439,-218,5,5 17,439,222,5,5
all hairpin-10 tubes W z/2 1 0,439,-237,5,5 -17,439,-218,5,5
all bend-10 tubes W z/2 1 0,439,-237,5,5 17,439,-218,5,5
all tube-110 tubes D z/2 1 -17,479,-218,5,5 -17,479,222,5,5
all tube-112 tubes D z/2 1 17,479,-218,5,5 17,479,222,5,5
all hairpin-11 tubes W z/2 1 0,479,-237,5,5 -17,479,-218,5,5
all bend-11 tubes W z/2 1 0,479,-237,5,5 17,479,-218,5,5
all header-0 tubes L y/2 1 -17,33,229,10,10 -17,486,229,10,10
all stub-0 tubes W z/2 1 -17,75,229,8,8 -17,75,296,8,8
all header-2 tubes L y/2 1 17,33,229,10,10 17,486,229,10,10
all stub-2 tubes W z/2 1 17,435,229,8,8 17,435,296,8,8
"""
def draw(a,s):
    plates(Kit("finned-heat-exchanger",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("finned-heat-exchanger",None,m),s,M,PLATES)
