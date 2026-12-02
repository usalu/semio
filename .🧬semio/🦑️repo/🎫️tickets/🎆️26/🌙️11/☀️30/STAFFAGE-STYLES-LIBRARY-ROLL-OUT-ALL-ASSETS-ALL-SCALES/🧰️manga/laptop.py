"""🖋️ A thin hinged screen meets a shallow keyboard deck with a broad trackpad."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['alu-anodised', 'display-glass', 'rubber-foot', 'keycap-plastic', 'hinge-steel']
NOTES=text(*["A thin hinged screen meets a shallow keyboard deck with a broad trackpad.","Ein dünner Klappbildschirm trifft auf eine flache Tastatur mit breitem Trackpad."])
DECISIONS=bilingual_decisions([["Key islands, hinge pockets and trackpad.","Tasteninseln, Scharniermulden und Trackpad."],["Five keyboard rows and bezel.","Fünf Tastenreihen und Displayrahmen."],["Keyboard block and trackpad.","Tastaturfeld und Trackpad."],["The lid and deck remain separate.","Deckel und Unterteil bleiben getrennt."]],["A thin hinged screen meets a shallow keyboard deck with a broad trackpad.","Ein dünner Klappbildschirm trifft auf eine flache Tastatur mit breitem Trackpad."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all shoe base K y/12 2 1,1.7,0,94,140 1,4,0,94,140
all deck base W y/12 0 0,3.8,0,104,151 0,9,0,109,156.5 0,13,0,109,156.5
all keyboard base D y/12 3 -30,12.9,0,49,142 -30,13.2,0,49,142
50 key4-4 base W y/12 3 -66,13.2,-126,6,8 -66,13.7,-126,6,8
50 key4-25 base W y/12 3 -66,13.2,-105,6,8 -66,13.7,-105,6,8
50 key4-46 base W y/12 3 -66,13.2,-84,6,8 -66,13.7,-84,6,8
50 key4-67 base W y/12 3 -66,13.2,-63,6,8 -66,13.7,-63,6,8
50 key4-88 base W y/12 3 -66,13.2,-42,6,8 -66,13.7,-42,6,8
50 key4-109 base W y/12 3 -66,13.2,-21,6,8 -66,13.7,-21,6,8
50 key4-130 base W y/12 3 -66,13.2,0,6,8 -66,13.7,0,6,8
50 key4-151 base W y/12 3 -66,13.2,21,6,8 -66,13.7,21,6,8
50 key4-172 base W y/12 3 -66,13.2,42,6,8 -66,13.7,42,6,8
50 key4-193 base W y/12 3 -66,13.2,63,6,8 -66,13.7,63,6,8
50 key4-214 base W y/12 3 -66,13.2,84,6,8 -66,13.7,84,6,8
50 key4-235 base W y/12 3 -66,13.2,105,6,8 -66,13.7,105,6,8
50 key4-256 base W y/12 3 -66,13.2,126,6,8 -66,13.7,126,6,8
50 key24-4 base W y/12 3 -46,13.2,-126,6,8 -46,13.7,-126,6,8
50 key24-25 base W y/12 3 -46,13.2,-105,6,8 -46,13.7,-105,6,8
50 key24-46 base W y/12 3 -46,13.2,-84,6,8 -46,13.7,-84,6,8
50 key24-67 base W y/12 3 -46,13.2,-63,6,8 -46,13.7,-63,6,8
50 key24-88 base W y/12 3 -46,13.2,-42,6,8 -46,13.7,-42,6,8
50 key24-109 base W y/12 3 -46,13.2,-21,6,8 -46,13.7,-21,6,8
50 key24-130 base W y/12 3 -46,13.2,0,6,8 -46,13.7,0,6,8
50 key24-151 base W y/12 3 -46,13.2,21,6,8 -46,13.7,21,6,8
50 key24-172 base W y/12 3 -46,13.2,42,6,8 -46,13.7,42,6,8
50 key24-193 base W y/12 3 -46,13.2,63,6,8 -46,13.7,63,6,8
50 key24-214 base W y/12 3 -46,13.2,84,6,8 -46,13.7,84,6,8
50 key24-235 base W y/12 3 -46,13.2,105,6,8 -46,13.7,105,6,8
50 key24-256 base W y/12 3 -46,13.2,126,6,8 -46,13.7,126,6,8
50 key44-4 base W y/12 3 -26,13.2,-126,6,8 -26,13.7,-126,6,8
50 key44-25 base W y/12 3 -26,13.2,-105,6,8 -26,13.7,-105,6,8
50 key44-46 base W y/12 3 -26,13.2,-84,6,8 -26,13.7,-84,6,8
50 key44-67 base W y/12 3 -26,13.2,-63,6,8 -26,13.7,-63,6,8
50 key44-88 base W y/12 3 -26,13.2,-42,6,8 -26,13.7,-42,6,8
50 key44-109 base W y/12 3 -26,13.2,-21,6,8 -26,13.7,-21,6,8
50 key44-130 base W y/12 3 -26,13.2,0,6,8 -26,13.7,0,6,8
50 key44-151 base W y/12 3 -26,13.2,21,6,8 -26,13.7,21,6,8
50 key44-172 base W y/12 3 -26,13.2,42,6,8 -26,13.7,42,6,8
50 key44-193 base W y/12 3 -26,13.2,63,6,8 -26,13.7,63,6,8
50 key44-214 base W y/12 3 -26,13.2,84,6,8 -26,13.7,84,6,8
50 key44-235 base W y/12 3 -26,13.2,105,6,8 -26,13.7,105,6,8
50 key44-256 base W y/12 3 -26,13.2,126,6,8 -26,13.7,126,6,8
50 key64-4 base W y/12 3 -6,13.2,-126,6,8 -6,13.7,-126,6,8
50 key64-25 base W y/12 3 -6,13.2,-105,6,8 -6,13.7,-105,6,8
50 key64-46 base W y/12 3 -6,13.2,-84,6,8 -6,13.7,-84,6,8
50 key64-67 base W y/12 3 -6,13.2,-63,6,8 -6,13.7,-63,6,8
50 key64-88 base W y/12 3 -6,13.2,-42,6,8 -6,13.7,-42,6,8
50 key64-109 base W y/12 3 -6,13.2,-21,6,8 -6,13.7,-21,6,8
50 key64-130 base W y/12 3 -6,13.2,0,6,8 -6,13.7,0,6,8
50 key64-151 base W y/12 3 -6,13.2,21,6,8 -6,13.7,21,6,8
50 key64-172 base W y/12 3 -6,13.2,42,6,8 -6,13.7,42,6,8
50 key64-193 base W y/12 3 -6,13.2,63,6,8 -6,13.7,63,6,8
50 key64-214 base W y/12 3 -6,13.2,84,6,8 -6,13.7,84,6,8
50 key64-235 base W y/12 3 -6,13.2,105,6,8 -6,13.7,105,6,8
50 key64-256 base W y/12 3 -6,13.2,126,6,8 -6,13.7,126,6,8
50 key80-4 base W y/12 3 10,13.2,-126,6,8 10,13.7,-126,6,8
50 key80-25 base W y/12 3 10,13.2,-105,6,8 10,13.7,-105,6,8
50 key80-46 base W y/12 3 10,13.2,-84,6,8 10,13.7,-84,6,8
50 key80-67 base W y/12 3 10,13.2,-63,6,8 10,13.7,-63,6,8
50 key80-88 base W y/12 3 10,13.2,-42,6,8 10,13.7,-42,6,8
50 key80-109 base W y/12 3 10,13.2,-21,6,8 10,13.7,-21,6,8
50 key80-130 base W y/12 3 10,13.2,0,6,8 10,13.7,0,6,8
50 key80-151 base W y/12 3 10,13.2,21,6,8 10,13.7,21,6,8
50 key80-172 base W y/12 3 10,13.2,42,6,8 10,13.7,42,6,8
50 key80-193 base W y/12 3 10,13.2,63,6,8 10,13.7,63,6,8
50 key80-214 base W y/12 3 10,13.2,84,6,8 10,13.7,84,6,8
50 key80-235 base W y/12 3 10,13.2,105,6,8 10,13.7,105,6,8
50 key80-256 base W y/12 3 10,13.2,126,6,8 10,13.7,126,6,8
100 row4 base L y/12 3 -66,13.2,0,5,131 -66,13.7,0,5,131
100 row24 base L y/12 3 -46,13.2,0,5,131 -46,13.7,0,5,131
100 row44 base L y/12 3 -26,13.2,0,5,131 -26,13.7,0,5,131
100 row64 base L y/12 3 -6,13.2,0,5,131 -6,13.7,0,5,131
100 row80 base L y/12 3 10,13.2,0,5,131 10,13.7,0,5,131
all trackpad base L y/12 0 60,12.9,0,32,53 60,13.3,0,32,53
all cover lid W y/12 0 1,15,0,106,156 1,19,0,106,156
all bezel lid K y/12 1 1.5,14.4,0,103.5,155 1.5,15,0,103.5,155
all glass lid L y/12 1 2.5,14,0,96.5,149 2.5,14.4,0,96.5,149
all hinge5 base D z/2 4 -103,13,-124,4,4 -103,13,-86,4,4
all hinge215 base D z/2 4 -103,13,86,4,4 -103,13,124,4,4
"""
def draw(a,s):
    plates(Kit("laptop",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("laptop",None,m),s,M,PLATES)
