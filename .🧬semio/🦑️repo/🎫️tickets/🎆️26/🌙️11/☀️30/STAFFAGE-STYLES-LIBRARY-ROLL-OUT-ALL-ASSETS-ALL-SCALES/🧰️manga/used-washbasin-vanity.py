"""🖋️ A mixer and vitreous basin sit over a white drawer beside the mirror cabinet on their pallet."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['vitreous-china', 'chrome-brass', 'melamine-chipboard', 'mdf-gloss', 'hardboard', 'aluminium-anodised', 'mirror-glass', 'float-glass', 'opal-acrylic', 'abs-endcap', 'pallet-spruce', 'zinc-steel', 'water']
NOTES=text(*["A mixer and vitreous basin sit over a white drawer beside the mirror cabinet on their pallet.","Eine Armatur und ein Keramikbecken stehen über einer weißen Schublade neben dem Spiegelschrank auf der Palette."])
DECISIONS=bilingual_decisions([["Drawer, light bar and two mirror leaves.","Schublade, Lichtleiste und zwei Spiegelflügel."],["Mixer, handle and divided mirrors.","Armatur, Griff und geteilte Spiegel."],["Open basin and pallet slots.","Offenes Becken und Palettenschlitze."],["Cabinet, vanity and mixer.","Schrank, Waschtisch und Armatur."]],["A mixer and vitreous basin sit over a white drawer beside the mirror cabinet on their pallet.","Eine Armatur und ein Keramikbecken stehen über einer weißen Schublade neben dem Spiegelschrank auf der Palette."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all runner-340 pallet L y/12 10 0,0,-340,600,60 0,21,-340,600,60
all block-340at1 pallet W y/12 10 -504,21,-340,77,60 -504,119,-340,77,60
all block-340at505 pallet W y/12 10 0,21,-340,77,60 0,119,-340,77,60
all block-340at1009 pallet W y/12 10 504,21,-340,77,60 504,119,-340,77,60
all runner0 pallet L y/12 10 0,0,0,600,60 0,21,0,600,60
all block0at1 pallet W y/12 10 -504,21,0,77,60 -504,119,0,77,60
all block0at505 pallet W y/12 10 0,21,0,77,60 0,119,0,77,60
all block0at1009 pallet W y/12 10 504,21,0,77,60 504,119,0,77,60
all runner340 pallet L y/12 10 0,0,340,600,60 0,21,340,600,60
all block340at1 pallet W y/12 10 -504,21,340,77,60 -504,119,340,77,60
all block340at505 pallet W y/12 10 0,21,340,77,60 0,119,340,77,60
all block340at1009 pallet W y/12 10 504,21,340,77,60 504,119,340,77,60
all slat0 pallet W y/12 10 0,119,-333,600,67 0,144,-333,600,67
all slat1 pallet W y/12 10 0,119,-166.5,600,67 0,144,-166.5,600,67
all slat2 pallet W y/12 10 0,119,0,600,67 0,144,0,600,67
all slat3 pallet W y/12 10 0,119,166.5,600,67 0,144,166.5,600,67
all slat4 pallet W y/12 10 0,119,333,600,67 0,144,333,600,67
all vanity-bottom vanity L y/12 2 67.5,144,0,226.5,292 67.5,167,0,226.5,292
all vanity-back vanity W y/12 4 -151,160,0,8,292 -151,642,0,8,292
all wall-282 vanity W y/12 2 70.5,158,-282,227.5,10 70.5,643,-282,227.5,10
all wall282 vanity W y/12 2 70.5,158,282,227.5,10 70.5,643,282,227.5,10
all drawer-front drawer W y/12 3 297.5,175,0,10.5,276 297.5,626,0,10.5,276
all drawer-bottom drawer L y/12 2 87,174,0,204,273 87,189,0,204,273
all pull drawer K y/12 1 316.5,550,0,12.5,109 316.5,564,0,12.5,109
50/100 pull-arm-100 drawer K y/12 1 308,548,-100,10,8 308,566,-100,10,8
50/100 pull-arm100 drawer K y/12 1 308,548,100,10,8 308,566,100,10,8
all mirror-back mirror L y/12 4 -331.5,145,0,67.5,288 -331.5,855,0,67.5,288
all glass-145 mirror W y/12 6 -257.5,167,-145,2.5,143 -257.5,839,-145,2.5,143
all glass145 mirror W y/12 6 -257.5,167,145,2.5,143 -257.5,839,145,2.5,143
all lamp mirror K y/12 8 -313.5,849,0,84.5,295 -313.5,904,0,84.5,295
all bowl-bottom basin W y/5 0 75,583,0,133,206 82,635,0,179,255 86,651,0,194,266
all basin-wall-266 basin W y/7 0 86,646,-236.74,194,30 87,697,-266,242,34
all basin-wall266 basin W y/7 0 86,646,236.74,194,30 87,697,266,242,34
all basin-end-125 basin W y/7 0 -99,647,0,28,246 -125,697,0,32,279
all basin-end304 basin W y/7 0 258,647,0,28,246 304,697,0,32,279
all tap-deck basin W y/12 0 -103.5,695,0,55.5,286 -103.5,708,0,55.5,286
all tap basin K y/2 1 -104,707,0,21,21 -104,800,0,18,18
all spout basin W x/3 1 -104,788,0,15,16 -26,782,0,15,14 7,767,0,10,12
all lever lever W x/2 1 -105,804,0,9,9 -45,838,0,9,9
50/100/200 waste basin K y/2 1 69,650,0,23,23 69,653,0,23,23
50 mirror-glint mirror L y/2 6 -254,687,-249,3,3 -254,811,-164,3,3
"""
def draw(a,s):
    plates(Kit("used-washbasin-vanity",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-washbasin-vanity",None,m),s,M,PLATES)
