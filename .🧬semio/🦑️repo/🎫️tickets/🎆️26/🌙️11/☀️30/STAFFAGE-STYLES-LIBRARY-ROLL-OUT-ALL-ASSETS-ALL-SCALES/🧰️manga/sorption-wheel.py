"""🖋️ A spoked desiccant rotor turns behind an open ring casing."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['galvanised-steel', 'silica-gel', 'painted-steel', 'epdm']
NOTES=text(*["A spoked desiccant rotor turns behind an open ring casing.","Ein Speichenrotor mit Trockenmittel dreht sich im offenen Ringgehäuse."])
DECISIONS=bilingual_decisions([["Honeycomb marks and spoke hubs","Wabenmarken und Speichennabe"],["Sector spokes and casing ring","Sektorspeichen und Gehäusering"],["Spoked wheel and feet","Speichenrad und Füße"],["Rotor and casing volume","Rotor- und Gehäusekörper"]],["A spoked desiccant rotor turns behind an open ring casing.","Ein Speichenrotor mit Trockenmittel dreht sich im offenen Ringgehäuse."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot-0 casing W y/12 0 -189,0,0,53,110 -189,75,0,53,110
all foot-2 casing W y/12 0 189,0,0,53,110 189,75,0,53,110
all matrix rotor L z/2 1 0,310,-72,280,280 0,310,72,280,280
all ring-0 casing W y/2 0 302,310,0,8,8 291.71,388.163,0,8,8
all ring-1 casing W y/2 0 291.71,388.163,0,8,8 261.54,461,0,8,8
all ring-2 casing W y/2 0 261.54,461,0,8,8 213.546,523.546,0,8,8
all ring-3 casing W x/2 0 151,571.54,0,8,8 213.546,523.546,0,8,8
all ring-4 casing W x/2 0 78.163,601.71,0,8,8 151,571.54,0,8,8
all ring-5 casing W x/2 0 0,612,0,8,8 78.163,601.71,0,8,8
all ring-6 casing W x/2 0 -78.163,601.71,0,8,8 0,612,0,8,8
all ring-7 casing W x/2 0 -151,571.54,0,8,8 -78.163,601.71,0,8,8
all ring-8 casing W x/2 0 -213.546,523.546,0,8,8 -151,571.54,0,8,8
all ring-9 casing W y/2 0 -261.54,461,0,8,8 -213.546,523.546,0,8,8
all ring-10 casing W y/2 0 -291.71,388.163,0,8,8 -261.54,461,0,8,8
all ring-11 casing W y/2 0 -302,310,0,8,8 -291.71,388.163,0,8,8
all ring-12 casing W y/2 0 -291.71,231.837,0,8,8 -302,310,0,8,8
all ring-13 casing W y/2 0 -261.54,159,0,8,8 -291.71,231.837,0,8,8
all ring-14 casing W y/2 0 -213.546,96.454,0,8,8 -261.54,159,0,8,8
all ring-15 casing W x/2 0 -213.546,96.454,0,8,8 -151,48.46,0,8,8
all ring-16 casing W x/2 0 -151,48.46,0,8,8 -78.163,18.29,0,8,8
all ring-17 casing W x/2 0 -78.163,18.29,0,8,8 0,8,0,8,8
all ring-18 casing W x/2 0 0,8,0,8,8 78.163,18.29,0,8,8
all ring-19 casing W x/2 0 78.163,18.29,0,8,8 151,48.46,0,8,8
all ring-20 casing W x/2 0 151,48.46,0,8,8 213.546,96.454,0,8,8
all ring-21 casing W y/2 0 213.546,96.454,0,8,8 261.54,159,0,8,8
all ring-22 casing W y/2 0 261.54,159,0,8,8 291.71,231.837,0,8,8
all ring-23 casing W y/2 0 291.71,231.837,0,8,8 302,310,0,8,8
all spoke-0 rotor D x/2 2 0,310,77,7,7 276,310,77,7,7
50 texture-00 rotor D y/2 1 125.932,332.916,74,2,2 111.711,372.487,74,2,2
50 texture-01 rotor D y/2 1 161.35,339.361,74,2,2 143.13,390.061,74,2,2
50 texture-02 rotor D y/2 1 196.769,345.806,74,2,2 174.549,407.635,74,2,2
all spoke-1 rotor D x/2 2 0,310,77,7,7 195.161,505.161,77,7,7
all spoke-2 rotor D y/2 2 0,310,77,7,7 0,586,77,7,7
50 texture-20 rotor D x/2 1 -62.487,421.711,74,2,2 -22.916,435.932,74,2,2
50 texture-21 rotor D x/2 1 -80.061,453.13,74,2,2 -29.361,471.35,74,2,2
50 texture-22 rotor D x/2 1 -97.635,484.549,74,2,2 -35.806,506.769,74,2,2
all spoke-3 rotor D x/2 2 -195.161,505.161,77,7,7 0,310,77,7,7
all spoke-4 rotor D x/2 2 -276,310,77,7,7 0,310,77,7,7
50 texture-40 rotor D y/2 1 -111.711,247.513,74,2,2 -125.932,287.084,74,2,2
50 texture-41 rotor D y/2 1 -143.13,229.939,74,2,2 -161.35,280.639,74,2,2
50 texture-42 rotor D y/2 1 -174.549,212.365,74,2,2 -196.769,274.194,74,2,2
all spoke-5 rotor D x/2 2 -195.161,114.839,77,7,7 0,310,77,7,7
all spoke-6 rotor D y/2 2 0,34,77,7,7 0,310,77,7,7
50 texture-60 rotor D x/2 1 22.916,184.068,74,2,2 62.487,198.289,74,2,2
50 texture-61 rotor D x/2 1 29.361,148.65,74,2,2 80.061,166.87,74,2,2
50 texture-62 rotor D x/2 1 35.806,113.231,74,2,2 97.635,135.451,74,2,2
all spoke-7 rotor D y/2 2 195.161,114.839,77,7,7 0,310,77,7,7
all hub rotor W z/2 2 0,310,72,31,31 0,310,92,27,27
all drive casing D y/4 2 228,49,-61,60,31 228,135,-61,60,31
"""
def draw(a,s):
    plates(Kit("sorption-wheel",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("sorption-wheel",None,m),s,M,PLATES)
