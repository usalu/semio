"""🖋️ Five curved blades stand in front of a ceramic storage core inside the wall sleeve."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['abs-plastic', 'motor-housing', 'ceramic-honeycomb', 'epp-foam']
NOTES=text(*["Five curved blades stand in front of a ceramic storage core inside the wall sleeve.","Fünf gebogene Schaufeln liegen vor dem keramischen Speicherkern in der Wandhülse."])
DECISIONS=bilingual_decisions([["Core cells show through the rotating blades.","Speicherzellen sind zwischen den Schaufeln sichtbar."],["Rotor and core stay on separate planes.","Rotor und Kern liegen auf getrennten Ebenen."],["Five swept tips surround the hub.","Fünf gebogene Spitzen rahmen die Nabe."],["A square tray borders the round sleeve.","Ein eckiges Gehäuse fasst die runde Hülse."]],["Five curved blades stand in front of a ceramic storage core inside the wall sleeve.","Fünf gebogene Schaufeln liegen vor dem keramischen Speicherkern in der Wandhülse."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all tray plate W y/12 0 0,-130,-115.5,130,4.5 0,130,-115.5,130,4.5
all sleeve ring L z/2 3 0,0,-112,98,98 0,0,108,98,98
all core-face core D z/2 2 0,0,108,91,91 0,0,111,91,91
50/100 cell5 core W y/2 2 -65,-43.116,111.7,1.7,1.7 -65,43.116,111.7,1.7,1.7
50/100 cell25 core W y/2 2 -45,-63.71,111.7,1.7,1.7 -45,63.71,111.7,1.7,1.7
50/100 cell45 core W y/2 2 -25,-73.885,111.7,1.7,1.7 -25,73.885,111.7,1.7,1.7
50/100 cell65 core W y/2 2 -5,-77.84,111.7,1.7,1.7 -5,77.84,111.7,1.7,1.7
50/100 cell85 core W y/2 2 15,-76.544,111.7,1.7,1.7 15,76.544,111.7,1.7,1.7
50/100 cell105 core W y/2 2 35,-69.707,111.7,1.7,1.7 35,69.707,111.7,1.7,1.7
50/100 cell125 core W y/2 2 55,-55.308,111.7,1.7,1.7 55,55.308,111.7,1.7,1.7
all blade0 rotor W x/4 0 31.715,-9.12,115,12,12 76.754,6.153,115,12,12
all heel0 rotor W x/3 0 12.024,-4.942,115,8,8 31.715,-9.12,115,8,8
all blade1 rotor W y/4 0 18.474,27.344,115,12,12 17.866,74.899,115,12,12
all heel1 rotor W y/3 0 8.416,9.908,115,8,8 18.474,27.344,115,8,8
all blade2 rotor W x/4 0 -65.712,40.136,115,12,12 -20.297,26.02,115,12,12
all heel2 rotor W y/3 0 -6.822,11.066,115,8,8 -20.297,26.02,115,8,8
all blade3 rotor W y/4 0 -58.478,-50.093,115,12,12 -31.018,-11.263,115,12,12
all heel3 rotor W x/3 0 -31.018,-11.263,115,8,8 -12.633,-3.069,115,8,8
all blade4 rotor W y/4 0 29.57,-71.096,115,12,12 1.127,-32.981,115,12,12
all heel4 rotor W y/3 0 1.127,-32.981,115,8,8 -0.985,-12.963,115,8,8
all hub rotor K z/2 1 0,0,111,24,24 0,0,120,21,21
"""
def draw(a,s):
    plates(Kit("decentralised-hrv-fan",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("decentralised-hrv-fan",None,m),s,M,PLATES)
