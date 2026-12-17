import pathlib,sys,re,json,copy
root=pathlib.Path(sys.argv[1])
pens={'retro':.002,'goofy':.04,'futuristic':.07}
def violin(s,style):
 if style=='retro':return not re.match('peg-|string-',s['id'])
 return s['id'] not in ['string0','string1','string-0','string-1','violin-string-0','violin-string-1']
def vanity(s,style):
 k=s['id']
 if k in ['waste','waste-grate','slat-3','deck-3','top-plank-3'] or re.match('reflected-light-|china-deck-1[0-3]$|bowl-quadrant-1[0-3]$',k):return False
 if k in ('slat-0','slat-1','slat-2') and style=='aquarell':
  for q in s['sections']:q['at'][0]=[.2,.6,1][int(k[-1])];q['rx']=.19333
 if k in ('deck-0','deck-1','deck-2') and style=='goofy':
  for q,r in zip(s['sections'],[.1584,.1633,.1633,.1584]):q['at'][0]=[.1633,.6,1.0367][int(k[-1])];q['rx']=r
 if k in ('top-plank-0','top-plank-1','top-plank-2') and style=='retro':
  for q in s['sections']:q['at'][2]=[-.26917,-.0025,.26417][int(k[-1])];q['rx']=.13083
 return True
def cistern(s,style):
 k=s['id']
 if k in ['outlet-cap','board-2','deck-board-3','throat'] or re.match('hinge-|seat-ring-1[0-3]$|bowl-wall-1[0-3]$',k):return False
 if k in ('board-0','board-1') and style=='goofy':
  for q,r in zip(s['sections'],[.1867,.1925,.1925,.1867]):q['at'][0]=[.1925,.6075][int(k[-1])];q['rx']=r
 if k.startswith('deck-board-') and style=='retro':
  s['solid']['z0'],s['solid']['z1']=[(-.3,-.105),(-.1,.095),(.1,.295)][int(k[-1])]
 return True
for n,draw in [('used-violin',violin),('used-washbasin-vanity',vanity),('used-wc-pan-cistern',cistern)]:
 for p in (root/n).glob('🎭️styles/*/🔣️.json'):
  style=p.parent.name
  t=p.read_text();obj=json.loads(t);r=obj['rendition']['representations'];g=r['500']['geometry']
  for view,items in copy.deepcopy(r['200']['geometry']).items():
   layers=[s for s in items if s['role']!='ground' and draw(s,style)]
   for s in layers:
    if style in pens:s['penMm']=pens[style]
   g[view]=layers+[s for s in g[view] if s['role']=='ground']
  notes=r['500']['decisions']
  def pair(en,de):return dict(en=en,de=de)
  if draw==violin:
   notes['proportions']=pair('The open lid rises behind the violin. The long strap extends beyond the tray in plan.','Der offene Deckel ragt hinter der Geige auf. Im Grundriss reicht der lange Gurt über die Schale hinaus.')
   notes['simplified']=pair('Six curved links describe the sling.','Sechs gebogene Glieder beschreiben den Gurt.') if style=='goofy' else pair('The strap follows its own joint. The fingerboard reads as a single dark bar.','Der Gurt folgt seinem eigenen Gelenk. Das Griffbrett erscheint als dunkler Balken.')
   notes['omitted']=pair('Individual strings and tuning marks.','Einzelne Saiten und Stimmmarken.')
  if draw==vanity:
   notes['proportions']=pair('The mirror and mixer rise above the basin within the width of the pallet.','Spiegel und Armatur ragen innerhalb der Palettenbreite über das Becken hinaus.')
   notes['simplified']=pair('Three broad planks form the upper deck.','Drei breite Bretter bilden das Oberdeck.') if style in ['goofy','retro','aquarell'] else pair('The pallet boards frame the cabinet and separate it from the ground.','Die Palettenbretter rahmen den Schrank ein und heben ihn vom Boden ab.')
   notes['omitted']=pair('Fine reflections and screw heads.','Feine Spiegelungen und Schraubenköpfe.')
  if draw==cistern:
   notes['proportions']=pair('The tank stands above the low pan. The pallet extends past the foot.','Der Spülkasten überragt die niedrige Schüssel. Die Palette ragt über den Fuß hinaus.')
   notes['simplified']=pair('Two rounded planks support the pan.','Zwei abgerundete Bretter tragen die Schüssel.') if style=='goofy' else pair('The closed lid hides the opening. The tank and its cover have separate outlines.','Der geschlossene Deckel verdeckt die Öffnung. Spülkasten und Abdeckung haben eigene Umrisse.')
   notes['omitted']=pair('Small fittings and internal valves.','Kleine Beschläge und innere Ventile.')
  for m in re.finditer(r'"500"\s*:\s*(?=\{)',t):
   i=m.end();d,end=json.JSONDecoder().raw_decode(t,i)
   if 'geometry'not in d:continue
   updated=t[:i]+json.dumps(r['500'],ensure_ascii=False,separators=(',',':'))+t[end:]
   assert json.loads(updated)==obj and p.read_text()==t
   p.write_text(updated);break
