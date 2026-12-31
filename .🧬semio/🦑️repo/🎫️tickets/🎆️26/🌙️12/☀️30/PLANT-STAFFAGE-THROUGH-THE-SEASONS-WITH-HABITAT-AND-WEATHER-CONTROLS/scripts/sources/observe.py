import json,glob,re
root='/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation'
F='https://web.archive.org/web/2023/https://www.srs.fs.usda.gov/pubs/misc/ag_654/volume_2/'
spring='Season only (spring): the window is the whole spring.'
autumn='Season only (autumn): the window is the whole autumn.'
table=[]
def load(n):
    p=f'{root}/{n}/🌱️habitat/🔣️.json'; return p,json.load(open(p))
def save(p,d): open(p,'w').write(json.dumps(d,ensure_ascii=False,indent=2)+'\n')
def edit(n,stage,station=None,window=None,note=None,ref=None,remove=False,why=''):
    p,d=load(n); h=d['habitat']; keep=[]; found=0
    for o in h['observations']:
        if o['stage']==stage and (station is None or o['station']==station):
            found+=1; old=f"{o['station']} {stage} {o['from']}-{o['to']}"; oldref=o['reference']
            if remove: table.append((n,old,'removed',why)); continue
            if window: o['from'],o['to']=window
            if ref:
                url,cid,cit=ref
                hit=[r for r in h['references'] if r['url']==url]
                if not hit: hit=[{'id':cid,'citation':cit,'url':url}]; h['references'].append(hit[0])
                o['reference']=hit[0]['id']
            r=[r for r in h['references'] if r['id']==o['reference']][0]
            if note and note not in r['citation']: r['citation']=r['citation'].rstrip(' .')+'. '+note
            new=f"{o['from']}-{o['to']}"
            if window or ref: table.append((n,old,new+(' (new source)' if ref else ''),why or r['url']))
        keep.append(o)
    assert found,(n,stage,station)
    h['observations']=keep
    used={o['reference'] for o in keep}
    if remove or ref: h['references']=[r for r in h['references'] if not (r['id']==oldref and oldref not in used and 'Hardiness' not in r['citation'] and ('nagoya' in r['url'] or 'resolveuid' in r['url'] and not used&{r['id']}))]
    save(p,d)
edit('agave','winter-rest',window=(335,59),note='Season only (winter): the window is the whole winter.',why='RHS: winter')
edit('agave','spring-growth',remove=True,why='PFAF page says nothing on the season of growth')
edit('italian-cypress','flowering',window=(335,59),note='Pollen is shed in late winter; the window is the whole winter.',why='en.wikipedia: late winter')
edit('honey-locust','leaf-out',window=(60,151),note=spring,why='UConn: late spring')
edit('hosta-clump','autumn-yellow',window=(244,334),note=autumn,why='t-online: autumn')
edit('miscanthus-grass','autumn-colour',window=(244,334),note=autumn,why='t-online: autumn, September for red sorts')
edit('olive-tree','fruit-ripe',window=(264,334),note='Harvest from late September to November.',why='PFAF: late September to November')
edit('tulip-tree','flowering',window=(91,181),ref=(F+'liriodendron/tulipifera.htm','silvics-tulip','Silvics of North America: Liriodendron tulipifera. Flowering from April to June.'),note='Flowering from April to June.',why='Silvics: April to June')
edit('tulip-tree','autumn-colour',window=(244,334),note=autumn,why='NC State: fall')
edit('windmill-palm','flowering',window=(60,151),note=spring,why='spring')
edit('weeping-willow','flowering',window=(60,151),note=spring,why='NC State: spring')
edit('sweetgum','leaf-out',window=(60,151),ref=('https://www.treesandshrubsonline.org/articles/liquidambar/liquidambar-styraciflua','tso-sweetgum','Trees and Shrubs Online: Liquidambar styraciflua.'),note='The first flush comes in spring: the window is the whole spring.',why='TSO: first flush in spring; NC State page has no leaf-out')
edit('sweetgum','autumn-colour',window=(244,334),note=autumn,why='NaturaDB: autumn')
edit('london-plane-pollarded','leaf-out','frankfurt-am-main',remove=True,why='NC State page has no leafing-out time')
edit('london-plane-pollarded','autumn-colour','new-york',window=(244,334),note=autumn,why='UConn: fall')
edit('apple-tree','fruit-ripe',window=(213,334),note='Fruit ripens in late summer and autumn.',why='NC State: late summer and fall')
edit('red-oak','flowering','frankfurt-am-main',window=(121,151),note='Flowers in May.',why='Uni Münster: May')
edit('red-oak','flowering','atlanta',window=(91,151),note='Flowers in April or May.',why='Silvics: April or May')
edit('lombardy-poplar','flowering',window=(80,120),note='Flowers late March to April.',why='LWF: Ende März bis April') if any(o['station']=='frankfurt-am-main' and o['stage']=='flowering' for o in load('lombardy-poplar')[1]['habitat']['observations']) else None
edit('tree-fern','crosiers','sydney',window=(244,59),ref=('https://anbg.gov.au/gnp/interns-2003/dicksonia-antarctica.html','anbg-dicksonia','Australian National Botanic Gardens: Dicksonia antarctica.'),note='New fronds in spring and summer: the window is both whole seasons.',why='ANBG: spring and summer')
for s in ('crosiers','unfurling'):
    edit('tree-fern',s,'london',window=(60,243),note='In growth from mid-spring to mid-summer; the window is the whole spring and summer.',why='RHS: mid-spring to mid-summer')
edit('european-larch','needle-flush','frankfurt-am-main',window=(86,115),note='Needle flush falls in the first spring season; DWD flyer 1991-2020: days 86 to 115 (length 30 days before apple bloom on 26 April).',why='DWD calendar names the season Erstfrühling')
edit('european-larch','needle-fall',window=(309,44),note='Needle fall falls in phenological winter: the window is the whole of it (101 days, DWD 1991-2020).',why='DWD calendar names the season Winter')
edit('english-oak','flowering','frankfurt-am-main',remove=True,why='the Hesse annex has no oak flowering')
edit('ginkgo','flowering',remove=True,why='Nagoya record page gives no date')
edit('ginkgo','leaf-fall',ref=('https://www.data.jma.go.jp/sakura/data/phn_013.html','jma-ginkgo-leaf-fall','Japan Meteorological Agency: ginkgo leaf-fall dates; Tokyo 4 December 2025 and 7 December 2026.'),why='JMA Tokyo 338 and 341; Nagoya page gives no date')
edit('small-leaved-lime','autumn-colour',window=(288,304),note='Leaves turn yellow late in October.',why='NW-FVA poster: spät im Oktober')
for n,stages,text in [
 ('hosta-clump',['flowering'],'Season only (summer): the window is the whole summer.'),
 ('stone-pine',['cones-ripe'],autumn),('privet-hedge',['fruit-ripe'],autumn),('saucer-magnolia',['fruit-ripe'],autumn),('crab-apple',['fruit-ripe'],autumn),
 ('maize-row',['ripe'],autumn),('windmill-palm',['fruit-ripe'],autumn),('norway-spruce',['cones-ripe'],autumn),('cherry-laurel',['fruit-ripe'],'Season only (summer): the window is the whole summer.'),
 ('snake-plant',['winter-rest'],'General advice for house plants; the species is not named.'),
 ('european-beech',['leaf-fall'],'UK average first leaf fall 8 October 2025.'),('field-maple',['leaf-fall'],'UK average first leaf fall 13 October 2025.')]:
    for s in stages: edit(n,s,note=text)
json.dump(table,open('/private/tmp/claude-501/s/257783524748/scratchpad/obs-changes.json','w'),ensure_ascii=False)
print(len(table))
