"""🖋️ Four paired scissor stages open beneath a guarded work platform."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['chassis-paint', 'scissor-steel', 'deck-steel', 'rail-steel', 'rubber']
NOTES=text(*["Four paired scissor stages open beneath a guarded work platform.","Vier Scherenstufen öffnen sich unter der umwehrten Arbeitsplattform."])
DECISIONS=bilingual_decisions([["Wheel hubs and cylinder eye","Radnaben und Zylinderöse"],["Joint pins, chassis and deck slide","Gelenkbolzen, Chassis und Schubdeck"],["Four linked stages and guard rails","Vier Scherenstufen und Geländer"],["Platform over the folded scissors","Plattform über Scherenpaket"]],["Four paired scissor stages open beneath a guarded work platform.","Vier Scherenstufen öffnen sich unter der umwehrten Arbeitsplattform."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all box chassis L y/7 0 0,175,0,900,399 0,459,0,900,399
all wheel-f0 wheel-f K z/2 4 660,152,-401,152,152 660,152,-291,152,152
50 hub-f0 wheel-f W z/2 2 660,152,-400,67,67 660,152,-404,67,67
all wheel-f2 wheel-f K z/2 4 660,152,291,152,152 660,152,401,152,152
50 hub-f2 wheel-f W z/2 2 660,152,400,67,67 660,152,404,67,67
all wheel-r0 wheel-r K z/2 4 -660,152,-401,152,152 -660,152,-291,152,152
50 hub-r0 wheel-r W z/2 2 -660,152,-400,67,67 -660,152,-404,67,67
all wheel-r2 wheel-r K z/2 4 -660,152,291,152,152 -660,152,401,152,152
50 hub-r2 wheel-r W z/2 2 -660,152,400,67,67 -660,152,404,67,67
all a-00 a1 W x/8 1 -728,460,-265,24,24 728,570,-265,24,24
all b-00 b1 D x/8 1 -728,570,-307,24,24 728,460,-307,24,24
all a-02 a1 W x/8 1 -728,460,265,24,24 728,570,265,24,24
all b-02 b1 D x/8 1 -728,570,307,24,24 728,460,307,24,24
all a-10 a2 W x/8 1 -728,570,-265,24,24 728,680,-265,24,24
all b-10 b2 D x/8 1 -728,680,-307,24,24 728,570,-307,24,24
all a-12 a2 W x/8 1 -728,570,265,24,24 728,680,265,24,24
all b-12 b2 D x/8 1 -728,680,307,24,24 728,570,307,24,24
all a-20 a3 W x/8 1 -728,680,-265,24,24 728,790,-265,24,24
all b-20 b3 D x/8 1 -728,790,-307,24,24 728,680,-307,24,24
all a-22 a3 W x/8 1 -728,680,265,24,24 728,790,265,24,24
all b-22 b3 D x/8 1 -728,790,307,24,24 728,680,307,24,24
all a-30 a4 W x/8 1 -728,790,-265,24,24 728,900,-265,24,24
all b-30 b4 D x/8 1 -728,900,-307,24,24 728,790,-307,24,24
all a-32 a4 W x/8 1 -728,790,265,24,24 728,900,265,24,24
all b-32 b4 D x/8 1 -728,900,307,24,24 728,790,307,24,24
all cylinder lift-cylinder L x/2 1 0,515,0,49,49 549,584,0,49,49
all piston lift-rod W x/2 1 549,584,0,24,24 700,604,0,24,24
all platform platform W y/12 2 0,900,0,915,405 0,990,0,915,405
all extension deck-ext L y/12 2 560,973,0,340,370 560,998,0,340,370
all post-0-0 platform D y/2 3 -850,993,-377,18,18 -850,2085,-377,18,18
all post-0-850 platform D y/2 3 0,993,-377,18,18 0,2085,-377,18,18
all post-0-1700 platform D y/2 3 850,993,-377,18,18 850,2085,-377,18,18
all top-0 platform W x/2 3 -865,2090,-377,20,20 865,2090,-377,20,20
all mid-0 platform W x/2 3 -865,1560,-377,20,20 865,1560,-377,20,20
all post-2-0 platform D y/2 3 -850,993,377,18,18 -850,2085,377,18,18
all post-2-850 platform D y/2 3 0,993,377,18,18 0,2085,377,18,18
all post-2-1700 platform D y/2 3 850,993,377,18,18 850,2085,377,18,18
all top-2 platform W x/2 3 -865,2090,377,20,20 865,2090,377,20,20
all mid-2 platform W x/2 3 -865,1560,377,20,20 865,1560,377,20,20
all gate-0 platform D z/2 3 -850,2090,-377,18,18 -850,2090,377,18,18
all gate-1700 platform D z/2 3 850,2090,-377,18,18 850,2090,377,18,18
"""
def draw(a,s):
    plates(Kit("scissor-lift",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("scissor-lift",None,m),s,M,PLATES)
