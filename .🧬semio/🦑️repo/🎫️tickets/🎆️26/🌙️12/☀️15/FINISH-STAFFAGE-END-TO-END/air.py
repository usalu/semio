exec(open(__file__.replace('air.py','remaining.py')).read().split("for n in sys.argv")[0])
def drawing(n,m,stack,views='efp'):
 global p,old,doc,patches
 p=get(n)[0].parent/'🎭️styles'/m/'🔣️.json'
 old=json.loads(p.read_text())
 doc=copy.deepcopy(old)
 patches=[]
 r=doc['rendition']
 g=r['representations']['500']['geometry']
 bodies={s['id']:s for s in r['volumes']['500']['body']}
 for viewpoint,l in zip('efp',g.values()):
  if viewpoint not in views:continue
  byid={s['id']:s for s in l}
  layers=[]
  for key in stack.split():
   if key.startswith('@'):
    if key[1:] in byid:layers.append(byid[key[1:]])
    continue
   keys=[key] if ':' not in key else [key.split(':')[0]+str(i) for i in range(int(key.split(':')[1]))]
   for part in keys:
    b=bodies[part]
    s={k:b[k] for k in ['id','bone','tone','swatch']}
    s.update(role='body',filled=True,z=1+len(layers)*.08)
    if m in ['goofy','retro','futuristic']:s['penMm']={'goofy':.04,'retro':.002,'futuristic':.07}[m]
    if b['kind']=='loft':
     s.update(kind='loft',sections=b['sections'])
    elif b['kind']=='extrude':
     plane=b['plane']
     outline=b['profile']
     if plane=='zx':outline=[[x,z] for z,x in outline]
     s.update(kind='poly',points=outline,closed=True,solid=dict(kind='extruded',sweep={'zx':'v','xy':'w','yz':'u'}[plane],z0=b['from'],z1=b['to']))
    else: raise ValueError(part)
    layers.append(s)
  for s in layers:
   if s['id'] in byid and s is byid[s['id']]:s['z']=1+layers.index(s)*.08
  l[:]=layers+[s for s in l if s['role'] in ['texture','ground'] and s['id'] not in {x['id'] for x in layers}]
 save()
D='ceiling-diffuser'
PUMP='circulation-pump'
H='decentralised-hrv-fan'
M='desktop-monitor'
F='duct-fan'
E='electric-fan-heater'
if D in sys.argv:
 drawing(D,'goofy','collar flange vane-0 vane-1 boss')
 drawing(D,'manga','neck flange outer middle inner cap')
 drawing(D,'aquarell','round-collar ceiling-flange louvre-0 louvre-1')
 drawing(D,'retro','collar-:12 backplate:4 flush-flange:4 deflector-0x0 deflector-0x1 deflector-0z2 deflector-0z3 lip-0:4 deflector-1x0 deflector-1x1 deflector-1z2 deflector-1z3 lip-1:4 centre-cap','ef')
if PUMP in sys.argv:
 drawing(PUMP,'goofy','@tails union-in union-out @volute motor glass terminal')
 drawing(PUMP,'manga','tails union18 union182 volute motor sight junction')
 drawing(PUMP,'aquarell','copper-pipe hex-union-left hex-union-right rear-cap asymmetric-volute motor-can sight-glass terminal-box')
 drawing(PUMP,'futuristic','inlet-rear inlet inlet-face outlet-rear outlet outlet-face volute-rear volute volute-face motor-cap impeller-:8 controller-rear controller controller-face readout','e')
 drawing(PUMP,'retro','neck-west tail-west union-west neck-east tail-east union-east iron-volute mount-flange motor-head bezel sight-glass indicator cable-gland junction-box terminal-lid','ep')
if H in sys.argv:
 drawing(H,'goofy','tray sleeve clay @blade-0 @blade-1 @blade-2 @blade-3 @blade-4 @hub')
 drawing(H,'aquarell','face-tray ceramic-cartridge foam-lip swept-blade-:5 hub-cover')
 drawing(H,'retro','tray-:4 rim-:4 sleeve:12 inlet:12 insulation:12 ceramic-store motor-mount-:3 reversing-vane-:3 rotor-bell','e')
if M in sys.argv:
 drawing(M,'goofy','base @neck back screen chin')
 drawing(M,'aquarell','monitor-base stand-neck rear-bulge tilted-bezel panel-glass')
 drawing(M,'manga','foot pedestal rear bezel screen','e')
 drawing(M,'futuristic','foot riser back display','e')
 drawing(M,'retro','lead-0 baseplate stem tilt-hinge rear-housing bezel screen','ep')
if F in sys.argv:
 drawing(F,'goofy','plate bell throat @blade-0 @blade-1 @blade-2 @blade-3 @blade-4 @motor')
 drawing(F,'aquarell','rear-duct wall-plate bell-mouth spider-:4 impeller-:5 motor-cap')
 drawing(F,'manga','trim bell inlet blade-root:5 blade-sweep:5 motor','fp')
 drawing(F,'retro','duct:8 mount-sector-:8 nozzle:8 return:8 spider-arm-:4 swept-blade-:4 motor-hub','e')
if E in sys.argv:
 drawing(E,'goofy','foot shell grille-seat @coil @guard-0 @guard-1 @dial')
 drawing(E,'aquarell','heater-shell carry-handle inlet-shadow fan-motor warm-element grille-slat-:4 selector')
 drawing(E,'manga','foot shell outlet bar83 bar133 bar183 bar225 dial blower')
 drawing(E,'futuristic','thermal-shell-rear thermal-shell thermal-shell-face grip-left-rear grip-left grip-left-face grip-right-rear grip-right grip-right-face grip-rear grip grip-face intake-rear intake intake-face vortex dial-rear dial dial-face','fp')
 drawing(E,'retro','rubber-foot-front rubber-foot-tail case inlet cap carry-arch outlet mesh louvre-:4')
