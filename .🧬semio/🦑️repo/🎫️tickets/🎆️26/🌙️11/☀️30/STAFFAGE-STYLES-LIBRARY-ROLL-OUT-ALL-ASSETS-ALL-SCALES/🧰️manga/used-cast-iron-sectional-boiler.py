"""🖋️ A sectional boiler has a blanked burner door and a bare control fascia."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['cast-iron', 'painted-steel', 'mineral-wool', 'steel', 'flue-steel', 'brass', 'softwood', 'aluminium']
NOTES=text(*["A sectional boiler has a blanked burner door and a bare control fascia.","Der Gliederkessel trägt eine verschlossene Brennertür und ein leeres Bedienpult."])
DECISIONS=bilingual_decisions([["Blanking bolts and empty dial sockets","Blindflanschschrauben und leere Instrumentenlöcher"],["Flue neck and cast door","Abgasstutzen und Gusstür"],["Iron jacket and slanted fascia","Gussmantel und Schrägpult"],["Boiler and bearer pair","Kessel und Holzlager"]],["A sectional boiler has a blanked burner door and a bare control fascia.","Der Gliederkessel trägt eine verschlossene Brennertür und ein leeres Bedienpult."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all bearer-0 bearers L y/12 6 162.5,0,0,62.5,310 162.5,100,0,62.5,310
all bearer-1 bearers L y/12 6 672.5,0,0,62.5,310 672.5,100,0,62.5,310
all jacket boiler L y/12 1 405,100,0,400,310 405,900,0,400,310
all console boiler W x/9 1 0,885,0,60,300 158,969,0,81,300 256,982,0,58,300
all burner-door boiler D x/4 0 -25,580,0,184,212 5,580,0,191,218
all blind boiler W x/2 3 -30,580,0,109,109 -22,580,0,111,111
all cleanout boiler D y/12 0 -6,209,0,12,181 -6,329,0,12,181
all flue boiler D x/2 4 803,732,0,75,75 980,732,0,75,75
100 casting-line-0 boiler D y/12 0 57,125,-309.5,4,1.5 57,863,-309.5,4,1.5
100 casting-line-1 boiler D y/12 0 182,125,-309.5,4,1.5 182,863,-309.5,4,1.5
100 casting-line-2 boiler D y/12 0 307,125,-309.5,4,1.5 307,863,-309.5,4,1.5
100 casting-line-3 boiler D y/12 0 432,125,-309.5,4,1.5 432,863,-309.5,4,1.5
100 casting-line-4 boiler D y/12 0 557,125,-309.5,4,1.5 557,863,-309.5,4,1.5
100 casting-line-5 boiler D y/12 0 682,125,-309.5,4,1.5 682,863,-309.5,4,1.5
50 socket-0 boiler K x/2 3 65,926,-164,18,18 75,926,-164,18,18
50 socket-1 boiler K x/2 3 65,926,-25,18,18 75,926,-25,18,18
50 socket-2 boiler K x/2 3 65,926,114,18,18 75,926,114,18,18
"""
def draw(a,s):
    plates(Kit("used-cast-iron-sectional-boiler",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-cast-iron-sectional-boiler",None,m),s,M,PLATES)
