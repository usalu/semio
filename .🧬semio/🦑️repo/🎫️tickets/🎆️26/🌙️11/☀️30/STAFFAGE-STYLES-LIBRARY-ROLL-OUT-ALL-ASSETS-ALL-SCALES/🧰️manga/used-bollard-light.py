"""🖋️ Four louvres surround an opal diffuser above a dented tube and buried anchor cage."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['alu-tube', 'alu-cast', 'steel-galv', 'pmma-opal', 'concrete', 'sand-fill']
NOTES=text(*["Four louvres surround an opal diffuser above a dented tube and buried anchor cage.","Vier Lamellen umgeben einen opalen Diffusor über einem verbeulten Rohr mit eingegrabenem Ankerkorb."])
DECISIONS=bilingual_decisions([["Cone lips, anchor bolts and mower scar.","Lamellenkanten, Ankerbolzen und Mäherspur."],["Four rings and the mounting plate.","Vier Ringe und die Montageplatte."],["Broad diffuser between dark louvres.","Breiter Diffusor zwischen dunklen Lamellen."],["Striped head above the concrete socket.","Gestreifter Kopf über Betonhülse."]],["Four louvres surround an opal diffuser above a dented tube and buried anchor cage.","Vier Lamellen umgeben einen opalen Diffusor über einem verbeulten Rohr mit eingegrabenem Ankerkorb."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all socket footing W y/2 4 0,-600,0,243,243 0,-576,0,250,250 0,-8,0,250,250 0,0,0,246,246
all body bollard W y/2 0 0,0,0,102,102 0,101,0,100,100 4,151,0,95,98 0,185,0,100,100 0,701,0,100,100
all plate cage K y/2 2 0,-8,0,130,130 0,11,0,130,130
all anchor-0 cage K y/2 2 65,-419,65,6,6 65,22,65,6,6
all anchor-1 cage K y/2 2 -65,-419,65,6,6 -65,22,65,6,6
all anchor-2 cage K y/2 2 65,-419,-65,6,6 65,22,-65,6,6
all anchor-3 cage K y/2 2 -65,-419,-65,6,6 -65,22,-65,6,6
all opal head W y/2 3 0,699,0,71,71 0,725,0,81,81 0,864,0,80,80 0,888,0,64,64
all louvre-0 head K y/2 1 0,714,0,104,104 0,721,0,102,102 0,740,0,73,73
all louvre-1 head K y/2 1 0,758,0,104,104 0,765,0,102,102 0,784,0,73,73
all louvre-2 head K y/2 1 0,802,0,104,104 0,809,0,102,102 0,828,0,73,73
all louvre-3 head K y/2 1 0,846,0,104,104 0,853,0,102,102 0,872,0,73,73
all cap head W y/2 1 0,876,0,106,106 0,886,0,100,100 0,900,0,54,54
50/100 dent bollard K y/2 0 43,131,84,5,3 50,157,83,4,4 53,169,85,1,1
50 sticker bollard W y/12 0 -18.5,516,97,11.5,3 -18.5,552,97,11.5,3
50/100/200 joint head K y/2 1 0,695,0,102,102 0,703,0,102,102
"""
def draw(a,s):
    plates(Kit("used-bollard-light",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-bollard-light",None,m),s,M,PLATES)
