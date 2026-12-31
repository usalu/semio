import json,glob,re,sys
root='/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation'
S=sys.argv[1]; idx=json.load(open(S+'/index.json'))
Z={'1a':-51.1,'1b':-48.3,'2a':-45.6,'2b':-42.8,'3a':-40.0,'3b':-37.2,'4a':-34.4,'4b':-31.7,'5a':-28.9,'5b':-26.1,'6a':-23.3,'6b':-20.6,'7a':-17.8,'7b':-15.0,'8a':-12.2,'8b':-9.4,'9a':-6.7,'9b':-3.9,'10a':-1.1,'10b':1.7,'11a':4.4}
L=lambda n:f'{root}/{n}/🌱️habitat/🔣️.json'
def zones(u):
    if u not in idx: return []
    t=open(f'{S}/{idx[u]}.txt').read(); i=t.find('USDA Plant Hardiness Zone')
    return re.findall(r'\b\d{1,2}[ab]\b',' '.join(t[i:].split('\n')[:14])) if i>=0 else []
def note(h,url,text,cid=None):
    hit=[r for r in h['references'] if r.get('url')==url]
    if not hit:
        hit=[{'id':cid,'citation':text,'url':url}]; h['references'].append(hit[0]); return hit[0]['id']
    r=hit[0]
    if text not in r['citation']: r['citation']=r['citation'].rstrip(' .')+'. '+text
    return r['id']
def pfaf(n): return 'https://pfaf.org/user/Plant.aspx?LatinName='+n
TSO='https://www.treesandshrubsonline.org/articles/'
value={'multi-stem-birch':-45.6,'scots-pine':-51.1,'lombardy-poplar':-34.4,'hosta-clump':-34.4,'prickly-pear':-12.2}
special={
 'multi-stem-birch':('https://plants.ces.ncsu.edu/plants/betula-pendula/','Hardiness: USDA zones 2a to 7b.'),
 'scots-pine':('https://www.conifers.org/pi/Pinus_sylvestris.php','Hardiness: USDA zone 1 to 4 depending on origin (1a = -51.1 °C).'),
 'lombardy-poplar':('https://www.naturadb.de/pflanzen/populus-nigra-italica/','Hardiness of \'Italica\': to -34 °C, climate zone 4.'),
 'hosta-clump':(pfaf('Hosta+sieboldiana'),'Plants For A Future: Hosta sieboldiana. Hardiness: USDA zones 4 to 8.'),
 'prickly-pear':(pfaf('Opuntia+ficus-indica'),'Hardiness: USDA zones 8 to 11.'),
 'agave':None,'apple-tree':None,'tree-fern':None,
 'atlas-cedar':None,
 'banana-plant':(pfaf('Musa+basjoo'),'Hardiness: USDA zones 7 to 10 (NC State gives 5a to 10b, rootstock survival).'),
 'crab-apple':('https://plants.ces.ncsu.edu/plants/malus-sylvestris/','Hardiness: USDA zones 4a to 8b (Trees and Shrubs Online gives 5 to 7; the lower limit is used).'),
 'common-ash':(pfaf('Fraxinus+excelsior'),'Hardiness: USDA zones 5 to 8.'),
 'common-reed':(pfaf('Phragmites+australis'),'Hardiness: USDA zones 4 to 10.'),
 'date-palm':(pfaf('Phoenix+dactylifera'),'Hardiness: USDA zones 8 to 12.'),
 'dawn-redwood':('https://www.conifers.org/cu/Metasequoia.php','Hardiness: zone 5 (NC State gives 4a to 8b, Trees and Shrubs Online 5 to 10).'),
 'european-larch':(TSO+'larix/larix-decidua/','Hardiness: USDA zones 3 to 6 (NC State gives 2a to 6b).'),
 'hawthorn':('https://plantdatabase.uconn.edu/detail.php?pid=149','Hardiness: zone 4.'),
 'saguaro-cactus':(pfaf('Carnegiea+gigantea'),'Hardiness: USDA zones 9 to 11.'),
 'shrub-rose':('https://www.chicagobotanic.org/plantcollections/plantfinder/rosa_meipeporia--landscape_rose','Hardiness: zones 5 to 9.'),
 'sunflower':(pfaf('Helianthus+annuus'),'Hardiness: USDA zones 2 to 11 (an annual: the limit only bounds perennation in the data).'),
 'stone-pine':('https://www.conifers.org/pi/Pinus_pinea.php','Hardiness: zone 8 (NC State gives 7a to 11b).'),
 'windmill-palm':(pfaf('Trachycarpus+fortunei'),'Hardiness: USDA zones 8 to 11 (NC State gives 7a to 11b).'),
}
estimate={
 'apple-tree':[('https://plants.ces.ncsu.edu/plants/malus-domestica/','Hardiness: USDA zones 4a to 9b (-34.4 °C); the file\'s -40 °C is an estimate from orchards in interior Alaska and Manitoba.')],
 'tree-fern':[('https://www.rhs.org.uk/plants/types/ferns/tree-ferns/growing-guide','Does not tolerate temperatures below -5 °C; the file\'s -6.7 °C is an estimate between this and USDA zones 7 to 10 of Plants For A Future.'),(pfaf('Dicksonia+antarctica'),'Plants For A Future: Dicksonia antarctica. Hardiness: USDA zones 7 to 10.')]}
table=[]
for p in sorted(glob.glob(root+'/*/🌱️habitat/🔣️.json')):
    n=p.split('/')[-3]; d=json.load(open(p)); h=d['habitat']; old=h['climate']['hardinessC']
    new=value.get(n,old); src=None
    if n in estimate:
        for i,(u,t) in enumerate(estimate[n]): note(h,u,t,'pfaf-dicksonia')
        if 'climate.hardinessC' not in h['estimates']: h['estimates'].insert(0,'climate.hardinessC')
        src='estimate'
    elif special.get(n):
        u,t=special[n]; note(h,u,t,'pfaf-hardiness' if n!='hosta-clump' else 'pfaf-hosta-sieboldiana'); src=u
    else:
        for r in h['references']:
            z=zones(r.get('url'))
            if z and Z[z[0]]==new:
                note(h,r['url'],f'Hardiness: USDA zones {z[0]} to {z[-1]}.' if n!='hydrangea' else f'Hardiness: USDA zones {z[0]} to {z[-1]}.'); src=r['url']; break
    if src is None and n=='agave': src='?'
    h['climate']['hardinessC']=new
    table.append((n,old,new,src))
    open(p,'w').write(json.dumps(d,ensure_ascii=False,indent=2)+'\n')
json.dump(table,open(S+'/../hardiness.json','w'))
for r in table:
    if r[3] in (None,'?'): print('NO SOURCE',r)
