"""🖋️ A single crowned burner and four cast fingers rise above the dark enamel tray."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel-enamel', 'brass', 'cast-iron', 'bakelite', 'flame', 'rubber']
NOTES=text(*["A single crowned burner and four cast fingers rise above the dark enamel tray.","Ein Brennerkranz und vier gusseiserne Finger stehen über dem Emailblech."])
DECISIONS=bilingual_decisions([["Brass crown, cap, supports and dial pointer.","Messingkranz, Kappe, Träger und Knopfmarke."],["Four fingers frame the cap.","Vier Finger rahmen die Kappe."],["The knob stands apart from the burner.","Der Knopf steht neben dem Brenner."],["The burner rises above its oblong tray.","Der Brenner ragt aus der länglichen Platte."]],["A single crowned burner and four cast fingers rise above the dark enamel tray.","Ein Brennerkranz und vier gusseiserne Finger stehen über dem Emailblech."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all plate hob W y/8 0 0,12,0,150,260 0,35,0,150,260
all underpan hob K y/12 0 0,0,0,139,247 0,15,0,139,247
all crown burner L y/2 1 0,35,0,46,46 0,67,0,44,44
all cap burner K y/2 2 0,67,0,47,47 0,75,0,46,46
all dial knob K y/4 3 105,31,0,18,19 105,56,0,17,18
all leg0 trivet K y/5 2 78.489,35,78.489,7,7 70.711,109,70.711,7,7
all finger0 trivet K x/6 2 33.234,108,33.234,6,6 71.418,108,71.418,6,6
all leg1 trivet K y/5 2 -78.489,35,78.489,7,7 -70.711,109,70.711,7,7
all finger1 trivet K z/6 2 -33.234,108,33.234,6,6 -71.418,108,71.418,6,6
all leg2 trivet K y/5 2 -78.489,35,-78.489,7,7 -70.711,109,-70.711,7,7
all finger2 trivet K x/6 2 -71.418,108,-71.418,6,6 -33.234,108,-33.234,6,6
all leg3 trivet K y/5 2 78.489,35,-78.489,7,7 70.711,109,-70.711,7,7
all finger3 trivet K z/6 2 71.418,108,-71.418,6,6 33.234,108,-33.234,6,6
50/100 tooth0 burner K y/2 1 42,53,0,2,2 42,65,0,2,2
50/100 tooth1 burner K y/2 1 32.174,53,26.997,2,2 32.174,65,26.997,2,2
50/100 tooth2 burner K y/2 1 7.293,53,41.362,2,2 7.293,65,41.362,2,2
50/100 tooth3 burner K y/2 1 -21,53,36.373,2,2 -21,65,36.373,2,2
50/100 tooth4 burner K y/2 1 -39.467,53,14.365,2,2 -39.467,65,14.365,2,2
50/100 tooth5 burner K y/2 1 -39.467,53,-14.365,2,2 -39.467,65,-14.365,2,2
50/100 tooth6 burner K y/2 1 -21,53,-36.373,2,2 -21,65,-36.373,2,2
50/100 tooth7 burner K y/2 1 7.293,53,-41.362,2,2 7.293,65,-41.362,2,2
50/100 tooth8 burner K y/2 1 32.174,53,-26.997,2,2 32.174,65,-26.997,2,2
50 pointer knob W x/2 3 105,56,0,2,2 114,56,9,2,2
"""
def draw(a,s):
    plates(Kit("gas-hob",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("gas-hob",None,m),s,M,PLATES)
