import sys; sys.path.insert(0, sys.argv[1])
from b07_bench import *
cat='🪑️objects'
for s in ['tealight','used-accordion','used-djembe-and-cajon','used-harmonium','used-moving-boxes','used-spring-rocker','used-steel-string-acoustic-guitar','used-trumpet','used-viola']:
    a=read(asset_path(cat,s))['asset']; g=a['representations']['500']
    row=[s,'realistic %d/%d/%d pen %s'%(len(g['geometry']['elevation']),len(g['geometry']['front']),len(g['geometry']['plan']),g['pens']['body'])]
    for st in STYLES:
        r5=read(style_path(cat,s,st))['rendition']['representations']['500']['geometry']
        row.append('%s %d/%d/%d'%(st,len(r5['elevation']),len(r5['front']),len(r5['plan'])))
    print(' | '.join(row))
