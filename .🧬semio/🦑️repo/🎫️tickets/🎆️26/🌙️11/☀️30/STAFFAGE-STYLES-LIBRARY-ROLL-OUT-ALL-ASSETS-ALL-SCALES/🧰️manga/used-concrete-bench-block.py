"""🖋️ Five weathered timber battens cap a chipped concrete block with recessed lifting sockets."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['concrete-weathered', 'robinia-greyed', 'algae-biofilm', 'steel-galvanised', 'stainless-a4']
NOTES=text(*["Five weathered timber battens cap a chipped concrete block with recessed lifting sockets.","Fünf verwitterte Holzleisten decken einen angeschlagenen Betonblock mit eingelassenen Hubösen."])
DECISIONS=bilingual_decisions([["Five boards, sockets and algae stain.","Fünf Leisten, Ösen und Algenfleck."],["Board gaps and two lifting points.","Brettfugen und zwei Hebepunkte."],["Three merged batten strips.","Drei verdichtete Leistenstreifen."],["One pale seat over a dark arris.","Eine helle Sitzfläche über dunkler Kante."]],["Five weathered timber battens cap a chipped concrete block with recessed lifting sockets.","Fünf verwitterte Holzleisten decken einen angeschlagenen Betonblock mit eingelassenen Hubösen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all block block W y/16 0 1000,0,0,993,242 1000,12,0,1000,250 1000,385,0,1000,250 998,405,1,993,243
50/100 batten-0 battens W y/9 1 1000,405,-176,800,40.48 1000,450,-176,800,40.48
50/100 batten-1 battens W y/9 1 1000,405,-88,800,40.48 1000,450,-88,800,40.48
50/100 batten-2 battens W y/9 1 1000,405,0,800,40.48 1000,450,0,800,40.48
50/100 batten-3 battens W y/9 1 1000,405,88,800,40.48 1000,450,88,800,40.48
50/100 batten-4 battens W y/9 1 1000,405,176,800,40.48 1000,450,176,800,40.48
200 batten-0 battens W y/9 1 1000,405,-146.667,800,67.467 1000,450,-146.667,800,67.467
200 batten-1 battens W y/9 1 1000,405,0,800,67.467 1000,450,0,800,67.467
200 batten-2 battens W y/9 1 1000,405,146.667,800,67.467 1000,450,146.667,800,67.467
500 batten-0 battens W y/9 1 1000,405,0,800,202.4 1000,450,0,800,202.4
50/100 socket-0 block K y/2 3 100,404,0,16,16 100,406,0,15,15
50/100 socket-1 block K y/2 3 1900,404,0,16,16 1900,406,0,15,15
50/100/200 shade block K y/12 2 947.5,38,249,920.5,2 947.5,53,249,920.5,2
50 spall block K x/3 0 93,389,241,4,7 176,380,245,8,7 228,387,246,2,4
"""
def draw(a,s):
    plates(Kit("used-concrete-bench-block",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-concrete-bench-block",None,m),s,M,PLATES)
