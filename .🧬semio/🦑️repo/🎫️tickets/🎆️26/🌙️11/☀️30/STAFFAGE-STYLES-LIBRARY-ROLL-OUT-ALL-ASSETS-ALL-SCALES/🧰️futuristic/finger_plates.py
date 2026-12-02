"""🖐️ Facet an individually dimensioned phalanx on its existing rig segment."""
def knuckles(sheet, side, sections):
    for segment,length,width,depth in sections:
        bone=f"{segment}-{side}"
        profile=[(-.001,-width*.7),(.002,-width),(length*.72,-width*.85),(length,-width*.45),(length,width*.45),(length*.68,width*.8),(.002,width),(-.001,width*.65)]
        sheet.plate(bone,bone,"hull-lift" if "proximal" in segment else "hull",profile,-depth,depth,mat="skin")
