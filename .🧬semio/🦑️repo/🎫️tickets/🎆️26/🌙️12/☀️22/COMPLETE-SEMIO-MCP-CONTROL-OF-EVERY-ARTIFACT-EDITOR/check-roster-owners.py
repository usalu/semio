# 🗺️ Checks that every editor kind of editor-roster.json is assigned to the package the gateway will ask a model of: the rule of installed_kinds_with_activation over the catalog's descriptors and activation events: python3 check-roster-owners.py [catalog folder]
import json,os,sys,collections
ticket=os.path.dirname(os.path.abspath(__file__))
catalog=sys.argv[1] if len(sys.argv)>1 else '.cache/native-mcp/sets/1/catalog'
registry=json.load(open(os.path.join(catalog,'🔌️plugins.json')))
roster=json.load(open(os.path.join(ticket,'editor-roster.json')))['artifactKinds']
wave={r['owningPlugin'] for r in roster}
descriptors={}
for row in registry:
    crate=row.get('cratePath') or ''
    path=os.path.join(crate.split('/📦️packages/')[0],'🔣️.json') if crate else ''
    if os.path.exists(path): descriptors[row['pluginId']]=(json.load(open(path))['manifest'],path)
claims=collections.defaultdict(set)
for row in registry:
    for event in row.get('activationEvents') or []:
        if event.startswith('on-artifact-kind:'): claims[event.split(':',1)[1]].add(row['pluginId'])
only=lambda kind,publisher: claims.get(kind)=={publisher}
owners=collections.defaultdict(set)
for plugin,(manifest,_) in descriptors.items():
    for app in manifest.get('apps',[]):
        if app['role']!='editor': continue
        kind=app['dialect']['artifactKind']
        def yields_to(publisher,other):
            return publisher!=plugin and only(kind,publisher) and any(d['pluginId']==publisher for d in manifest.get('dependencies') or []) and any(
                hosted['owner']==publisher and only(hosted['id'],publisher) and hosted['id'] in claims and any(own['id']==app['id'] and own['role']=='editor' and hosted['id'] in [k['id'] for k in own.get('artifactKinds',[])] for own in other.get('apps',[]))
                for hosted in manifest.get('hostedArtifactKinds') or [])
        if not any(yields_to(publisher,other) for publisher,(other,_) in descriptors.items()): owners[kind].add(plugin)
print(len(descriptors),'descriptors;',len(roster),'roster kinds; packages of the wave:',len(wave))
wrong=0
for row in roster:
    found=sorted(owners.get(row['artifactKind'],[]))
    if found!=[row['owningPlugin']]: wrong+=1; print('  ',row['artifactKind'],'roster',row['owningPlugin'],'gateway',found or 'no owner')
print(wrong,'kinds assigned differently;','editor kinds outside the roster:',sorted(set(owners)-{r['artifactKind'] for r in roster}))
