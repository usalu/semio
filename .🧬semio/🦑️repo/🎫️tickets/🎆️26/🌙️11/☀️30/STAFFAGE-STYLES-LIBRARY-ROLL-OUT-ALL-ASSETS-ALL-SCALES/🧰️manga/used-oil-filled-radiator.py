"""🖋️ Nine pressed fins stand on castor outriggers beside a control tower and coiled lead."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['enamelled-steel', 'housing-plastic', 'knob-plastic', 'pvc-cord', 'painted-steel', 'castor-polyamide', 'castor-rubber', 'felt-pad']
NOTES=text(*["Nine pressed fins stand on castor outriggers beside a control tower and coiled lead.","Neun Pressrippen stehen auf Rollenauslegern neben Bedienkopf und Kabelwicklung."])
DECISIONS=bilingual_decisions([["Nine fins, winder, replacement dial and castors.","Neun Rippen, Wickler, Ersatzknopf und Rollen."],["Separate fin gaps and thermostat.","Offene Rippenabstände und Thermostat."],["Fin bank above two wheel bars.","Rippenblock über zwei Rollenträgern."],["Finned body on a folded pad.","Rippenkörper auf gefalteter Unterlage."]],["Nine pressed fins stand on castor outriggers beside a control tower and coiled lead.","Neun Pressrippen stehen auf Rollenauslegern neben Bedienkopf und Kabelwicklung."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all blanket blanket L y/6 7 0,0,0,225,300 0,12,0,225,300
all fin0 fins W y/4 0 0,101,-118,63,7 0,143,-118,91,11 0,586,-118,91,11 0,641,-118,76,8 0,652,-118,57,6
50/100 stamp0 fins L y/2 0 78,187,-109,3,3 78,554,-109,3,3
all fin1 fins W y/4 0 0,101,-78,63,7 0,143,-78,91,11 0,586,-78,91,11 0,641,-78,76,8 0,652,-78,57,6
all fin2 fins W y/4 0 0,101,-38,63,7 0,143,-38,91,11 0,586,-38,91,11 0,641,-38,76,8 0,652,-38,57,6
50/100 stamp2 fins L y/2 0 78,187,-29,3,3 78,554,-29,3,3
all fin3 fins W y/4 0 0,101,2,63,7 0,143,2,91,11 0,586,2,91,11 0,641,2,76,8 0,652,2,57,6
all fin4 fins W y/4 0 0,101,42,63,7 0,143,42,91,11 0,586,42,91,11 0,641,42,76,8 0,652,42,57,6
50/100 stamp4 fins L y/2 0 78,187,51,3,3 78,554,51,3,3
all fin5 fins W y/4 0 0,101,82,63,7 0,143,82,91,11 0,586,82,91,11 0,641,82,76,8 0,652,82,57,6
all fin6 fins W y/4 0 0,101,122,63,7 0,143,122,91,11 0,586,122,91,11 0,641,122,76,8 0,652,122,57,6
50/100 stamp6 fins L y/2 0 78,187,131,3,3 78,554,131,3,3
all fin7 fins W y/4 0 0,101,162,63,7 0,143,162,91,11 0,586,162,91,11 0,641,162,76,8 0,652,162,57,6
all fin8 fins W y/4 0 0,101,202,63,7 0,143,202,91,11 0,586,202,91,11 0,641,202,76,8 0,652,202,57,6
50/100 stamp8 fins L y/2 0 78,187,211,3,3 78,554,211,3,3
all collector fins L z/2 0 0,139,-132,41,38 0,139,220,41,38
all tower housing W y/5 1 0,107,-171,62,43 0,552,-171,71,42 0,631,-168,57,39
all knob knob K z/2 2 0,552,-221,26,26 0,552,-206,26,26
all winder housing D y/5 3 0,177,-213.5,45,9.5 0,258,-213.5,45,9.5
all outrigger7 feet L y/12 4 0,66,-143,124,18 0,85,-143,124,18
all wheel4-7 castors K z/2 5 -96,39,-159,27,27 -96,39,-127,27,27
all wheel196-7 castors K z/2 5 96,39,-159,27,27 96,39,-127,27,27
all outrigger318 feet L y/12 4 0,66,168,124,18 0,85,168,124,18
all wheel4-318 castors K z/2 5 -96,39,152,27,27 -96,39,184,27,27
all wheel196-318 castors K z/2 5 96,39,152,27,27 96,39,184,27,27
"""
def draw(a,s):
    plates(Kit("used-oil-filled-radiator",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-oil-filled-radiator",None,m),s,M,PLATES)
