import json,re,os,sys,shutil,glob
ROOT=sys.argv[1]; NORM='✏️s/🔌️plugins/📕️norm/'; EN='🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/'; S=f'{ROOT}/{NORM}🗿️artifacts/{EN}'
rd=lambda p:open(p,encoding='utf-8').read()
def wr(p,t): os.makedirs(os.path.dirname(p),exist_ok=True); open(p,'w',encoding='utf-8').write(t)
def sub(t,a,b,n=1): assert t.count(a)==n,(t.count(a),a[:140]); return t.replace(a,b)
def ed(p,*s):
    t=rd(p)
    for a,b in s: t=sub(t,a,b)
    wr(p,t)
kebab=lambda c:re.sub(r'(?<=[a-z0-9])(?=[A-Z])','-',c).lower(); snake=lambda c:kebab(c).replace('-','_'); up=lambda c:c[0].upper()+c[1:]
SM={'planar':('Two planar models, one per direction','Zwei ebene Modelle, eines je Richtung'),'spatial':('Spatial model','Räumliches Modell'),'unstated':('Not stated','Nicht angegeben')}
AM={'derived':('Derived from the model','Aus dem Modell abgeleitet'),'lf':('Lateral force','Ersatzkraftverfahren'),'mrs':('Modal response spectrum','Modales Antwortspektrenverfahren'),'pushover':('Nonlinear static (pushover)','Nichtlinear statisch (Pushover)'),'nlth':('Nonlinear time history','Nichtlineare Zeitverlaufsberechnung')}
F=[
 dict(t='buildings',f='analysisMethod',mk='change-building-storey-stiffness-basis',k='change-building-analysis-method',mf='storeyStiffnessBasis',ty='AnalysisMethodChoice',opts=AM,default='derived',demo='lf',en='Analysis method of the seismic action effects',de='Berechnungsverfahren der Erdbebeneinwirkungen',
   doc='🧭 Analysis method behind the seismic action effects of the building (EN 1998-1 4.3.3): lateral force, modal response spectrum, nonlinear static (pushover) or nonlinear time history; `derived` leaves the method unstated.'),
 dict(t='buildings',f='structuralModel',mk='change-building-storey-stiffness-basis',k='change-building-structural-model',mf='storeyStiffnessBasis',ty='StructuralModel',opts=SM,default='unstated',demo='spatial',en='Structural model of the seismic action effects',de='Tragwerksmodell der Erdbebeneinwirkungen',
   doc='🧊 Structural model behind the seismic action effects (EN 1998-1 4.2.3.1, Table 4.1): two planar models, one per direction, or a spatial model; `unstated` while nothing is stated.'),
 dict(t='assessments',f='retrofitChordRotationYieldRad',mk='change-assessment-chord-yield-rad',k='change-assessment-retrofit-yield-rad',mf='chordRotationYieldRad',ty='f64',default=0.0,demo=0.01,en='Yield chord rotation θ_y after the retrofit (0 = none)',de='Fließ-Sehnendrehwinkel θ_y nach der Ertüchtigung (0 = keiner)',
   doc='🔧 Yield chord rotation θ_y after the retrofit from a test, an approval or a separate calculation; it counts only with `retrofit_capacity_source`; 0 = none.'),
 dict(t='assessments',f='retrofitChordRotationUltimateRad',mk='change-assessment-chord-ult-rad',k='change-assessment-retrofit-ult-rad',mf='chordRotationUltimateRad',ty='f64',default=0.0,demo=0.04,en='Ultimate chord rotation θ_um after the retrofit (0 = none)',de='Bruch-Sehnendrehwinkel θ_um nach der Ertüchtigung (0 = keiner)',
   doc='🔧 Ultimate chord rotation θ_um after the retrofit from a test, an approval or a separate calculation; it counts only with `retrofit_capacity_source`; 0 = none.'),
 dict(t='assessments',f='retrofitCapacitySource',mk='change-assessment-supported-building-id',k='change-assessment-retrofit-source',mf='supportedBuildingId',ty='String',default='',demo='Test report 17/2026',en='Source of the capacity after the retrofit',de='Quelle der Tragfähigkeit nach der Ertüchtigung',
   doc='🧾 Source of the two chord rotations after the retrofit: test report, approval or calculation.'),
 dict(t='tieBeams',f='displacementLimitSource',mk='change-tie-beam-foundation-a-id',k='change-tie-beam-displacement-limit-source',mf='foundationAId',ms=('foundation_a_id','foundation-a-id'),ty='String',default='',demo='Structural calculation, section 4',en='Source of the displacement limit',de='Quelle der Verschiebungsgrenze',
   doc='🧾 Source of the displacement limit: calculation, approval or standard with its clause; without it the limit proves nothing.'),
]
pas=lambda k:''.join(up(w) for w in k.split('-'))
# record names of the models, as the leaves spell them
M=S+'🧬️schema/🧬️mutations/'; FX=S+'🧪️tests/🧫️fixtures/🧬️mutations/'
def folder(k): return next(d for d in os.listdir(M) if d.endswith(k) and re.sub(r'^[^a-z]+','',d)==k)
def ren(t,x):
    """the model text with every spelling of the model mutation and field renamed"""
    mk,k=x['mk'],x['k']
    out=t.replace(mk,k).replace(mk.replace('-','_'),k.replace('-','_')).replace(pas(mk),pas(k)).replace(pas(mk)[0].lower()+pas(mk)[1:],pas(k)[0].lower()+pas(k)[1:])
    a,b=x['mf'],x['f']
    out=out.replace(mk[7:],k[7:])
    for q,r in ((x.get('ms',(snake(a),))[0],snake(b)),(x['ms'][1] if 'ms' in x else kebab(a),kebab(b)),('new'+up(a),'new'+up(b))): out=re.sub(r'(?<![A-Za-z0-9])'+re.escape(q)+r'(?![A-Za-z0-9])',r,out)
    return re.sub(r'(?<![A-Za-z])'+a+r'(?![A-Za-z])',b,out)
def rust(t,x):
    t=ren(t,x)
    return t.replace('en1998_model::StiffnessBasis','en1998_model::'+x['ty']) if x['ty'] not in('f64','String') else t
def by_order(fn):
    """run fn over the fields so that several fields of one model keep their order behind it"""
    for x in reversed(F): fn(x)
# 1 schemas
def schema(p,root):
    t=rd(p); d=json.loads(t)['$defs']
    for rec,tb in(('En1998Building','buildings'),('En1998Assessment','assessments'),('En1998TieBeam','tieBeams')):
        o=json.dumps
        m=re.search(rf'^    "{rec}": ?\{{.*$',t,re.M); line=m[0]; body=line.rstrip(','); comma=line[len(body):]; head=re.match(rf'    "{rec}": ?',body)[0]
        v=json.loads(body[len(head):]); compact=json.dumps(v,ensure_ascii=False,separators=(',',':'))==body[len(head):]
        spaced=json.dumps(v,ensure_ascii=False)==body[len(head):]
        new=[x for x in F if x['t']==tb]
        for x in new:
            v['required'].append(x['f']); v['properties'][x['f']]=prop(x,root)
        if compact: s=json.dumps(v,ensure_ascii=False,separators=(',',':'))
        elif spaced: s=json.dumps(v,ensure_ascii=False)
        else:
            s=body[len(head):]; last=list(json.loads(s)['properties'])[-1-0]
            names=json.loads(s)['required']; s=sub(s,f'"{names[-1]}"]',f'"{names[-1]}"'+''.join(f',"{x["f"]}"' for x in new)+']'); assert s.endswith('}}}')
            s=s[:-2]+','+','.join(f'"{x["f"]}":'+json.dumps(prop(x,root),ensure_ascii=False,separators=(',',':')) for x in new)+'}}'
            assert json.loads(s)==v,rec
        t=t[:m.start()]+head+s+comma+t[m.end():]
    m=re.search(r'^    "StiffnessBasis": ?\{.*$',t,re.M); line=m[0]
    e=json.loads(line[line.index(':')+1:].rstrip(',')); e.update(title='StructuralModel',enum=list(SM)); e['x-semio-ui']={'options':{k:dict(en=a,de=b) for k,(a,b) in SM.items()}} if 'x-semio-ui' in e else None
    if e['x-semio-ui'] is None: del e['x-semio-ui']
    if 'x-semio-protobuf-enum-numbers' in e: e['x-semio-protobuf-enum-numbers']={k:i for i,k in enumerate(SM)}
    sp='": {' in line[:40]
    n='    "StructuralModel":'+(' ' if sp else '')+(json.dumps(e,ensure_ascii=False) if json.dumps(e,ensure_ascii=False).count('": ')and ', "' in line else json.dumps(e,ensure_ascii=False,separators=(',',':')))
    t=t[:m.end()].rstrip(',')+',\n'+n+(',' if line.endswith(',') else '')+t[m.end():]
    json.loads(t); wr(p,t)
def prop(x,root):
    if root is None: raise 0
    ty={'f64':{'type':'number'},'String':{'type':'string'}}.get(x['ty'],{'$ref':'#/$defs/'+x['ty']})
    ui={'label':{'en':x['en'],'de':x['de']}}
    if x['ty']=='f64': ui.update(widget='stepper',precision=3,step=0.001)
    if x['ty']=='String': ui.update(widget='text')
    return {**ty,'x-semio-ui':ui,'x-semio-rust':{'doc':[x['doc']]}} if root=='snapshot' else ROOTPROP(x,ty,ui)
SNAP=S+'🧬️schema/📸️snapshot/🔣️.json'; RT=S+'🧬️schema/🔣️.json'; DF=S+'🧬️schema/🔺️diff/🔣️.json'
r0=json.loads(rd(RT))['$defs']['En1998Building']['properties']['storeyStiffnessBasis']; g0=json.loads(rd(RT))['$defs']['En1998Building']['properties']['nonstructuralGammaA']
def ROOTPROP(x,ty,ui):
    m=g0 if x['ty']=='f64' else r0
    return {**ty,**({'x-semio-ui':ui} if 'x-semio-ui' in m else {}),**({'x-semio-rust':{'doc':[x['doc']]}} if 'x-semio-rust' in m else {})}
print('root models',r0,g0)
schema(SNAP,'snapshot'); schema(RT,'root')
t=rd(DF); base='https://json.schemas.assets.semio-tech.com/s/norm-eurocode/en1998/snapshot.json#/$defs/'
for rec,tb,last in(('En1998BuildingPatch','buildings','nonstructuralGammaA'),('En1998AssessmentPatch','assessments','analysisMethod'),('En1998TieBeamPatch','tieBeams','displacementLimit')):
    m=re.search(rf'^    "{rec}": ?\{{.*$',t,re.M); assert m,rec; line=m[0]; tail=re.search(r'\}\}\}?,?$',line)[0]; assert re.search(r'\]\}\}\},?$',line),line[-60:]
    cut=len(line)-(3 if line.endswith(',') else 2)
    add=','.join(f'"{x["f"]}":{{"anyOf":[{{"$ref":"{base}{rec[:-5]}/properties/{x["f"]}"}},{{"type":"null"}}]}}' for x in F if x['t']==tb)
    t=t[:m.start()]+line[:cut]+','+add+line[cut:]+t[m.end():]
json.loads(t); wr(DF,t)
# 2 leaves
tags=[int(re.search(r'"binaryTag": (\d+)',rd(p))[1]) for p in glob.glob(M+'*/🔣️.json') if '"binaryTag"' in rd(p)]; tag=max(tags)+1
for x in F:
    src,dst=folder(x['mk']),'✏️'+x['k']; x['dir']=dst; x['tag']=tag; tag+=1
    for f in('🦀️.rs','🔺️diff/🦀️.rs','↩️inverse/🦀️.rs'): 
        t=rust(rd(M+src+'/'+f),x)
        if f=='🦀️.rs':
            l=re.search(r'LocalizedLabel::native\("Change ([^"]*)", "([^"]*) ändern"\)',t); assert l; t=t.replace(l[0],f'LocalizedLabel::native("Change {x["en"]}", "{x["de"]} ändern")')
        assert x['mk'] not in t; wr(M+dst+'/'+f,t)
    j=json.loads(ren(rd(M+src+'/🔣️.json'),x)); j['displayName']='Change '+x['en']; j['binaryTag']=x['tag']; j['owner']=re.sub(r'[^/]*$',dst,j['owner']); wr(M+dst+'/🔣️.json',json.dumps(j,ensure_ascii=False,indent=2)+'\n')
    j=json.loads(ren(rd(M+src+'/🧬️schema/🔣️.json'),x)); v=j['properties']['new'+up(x['f'])]; v['x-semio-ui']['label']={'en':x['en'],'de':x['de']}
    if x.get('opts'):
        v['enum']=list(x['opts']); v['x-semio-ui']['options']={k:dict(en=a,de=b) for k,(a,b) in x['opts'].items()}; v['x-semio-rust']['type']='semio_s_artifact_norm_en1998_model::'+x['ty']
    wr(M+dst+'/🧬️schema/🔣️.json',json.dumps(j,ensure_ascii=False,indent=2)+'\n')
    old=M+src+'/🧬️schema/🟦️.ts'; wr(M+dst+'/🧬️schema/🟦️.ts',ren(rd(old),x))
# 3 rows that follow the model row
def lines(p,want,need=True,post=lambda l,x:l,skip=()):
    t=rd(p).split('\n'); n=0
    for x in reversed(F):
        i=0
        while i<len(t):
            l=t[i]
            if want(l,x) and not any(s in l for s in skip): t.insert(i+1,post(rust(l,x),x)); n+=1; i+=1
            i+=1
    assert n or not need,p; wr(p,'\n'.join(t)); return n
has=lambda l,x:any(re.search(r'(?<![A-Za-z0-9_-])'+re.escape(q)+r'(?![A-Za-z0-9_-])',l) for q in(x['mk'],x['mk'].replace('-','_'),pas(x['mk'])))
def demo(l,x):
    v={'f64':repr(x['demo']),'String':f'String::from("{x["demo"]}")'}.get(x['ty']) or f'semio_s_artifact_norm_en1998_model::{x["ty"]}::{up(x["demo"])}'
    return re.sub(rf'(new_{snake(x["f"])}: ).*?( \}}\)\),?)$',lambda m:m[1]+v+m[2],l) if f'new_{snake(x["f"])}: ' in l else l
n=[lines(M+'🎲️demo-cases/🦀️.rs',has,post=demo),lines(M+'🧭️edit-rules/🦀️.rs',has),lines(M+'🦀️.rs',has),lines(S+'🧪️tests/🫨️mutate-en1998-1/🥒️.feature',has),lines(S+'🚪️io/📝️text/🧬️mutations/🦀️.rs',has)]
print('row inserts demo, rules, kinds, feature, text dispatch',n)
def blocks(p,start,length):
    t=rd(p).split('\n'); n=0
    for x in reversed(F):
        for i in [i for i,l in enumerate(t) if start(l,x)][::-1]:
            k=length(t,i); t[i+k:i+k]=[rust(l,x) for l in t[i:i+k]]; n+=1
    wr(p,'\n'.join(t)); return n
n=0
for d in os.listdir(M):
    p=M+d+'/🦀️.rs'
    if not re.match(r'^[🧱🏢🏗]',d) or not os.path.isfile(p) or 'pub mod ' not in rd(p) and 'pub use' not in rd(p) or folder.__call__ and d in {x['dir'] for x in F}: continue
    t=rd(p)
    for x in reversed(F):
        a=x['mk'].replace('-','_'); b=x['k'].replace('-','_')
        if f'pub mod {a};' in t:
            m=re.search(rf'#\[path = "[^"]*{re.escape(x["mk"])}/🦀️\.rs"\]\npub mod {a};\n',t); assert m,d
            t=t.replace(m[0],m[0]+f'#[path = "../{x["dir"]}/🦀️.rs"]\npub mod {b};\n'); l=re.search(rf'^    {pas(x["mk"])}\(.*\),$',t,re.M); assert l,(d,x['mk']); t=t.replace(l[0],l[0]+'\n'+ren(l[0],x)); n+=1
        elif re.search(rf'pub use [^;]*\b{a}\b',t): t=re.sub(rf'(pub use [^;]*\b{a})\b',rf'\1, {b}',t,count=1); n+=1
    wr(p,t)
print('group mounts and re-exports',n)
for q in('🏢️buildings','🧱️members','🏗️foundations'):
    p=S+f'🚪️io/📝️text/🧬️mutations/{q}/🦀️.rs'; lines(p,lambda l,x:l.startswith('use ') and has(l,x))
    def ln(t,i):
        k=i; e=0
        while e<2: e+=t[k]=='}'; k+=1
        return k-i+1
    print(q,blocks(p,lambda l,x:l==f'/// ✍️ Prints `{x["mk"]}` as an op-text line.',ln))
print('mutate cases',blocks(S+'🧪️tests/🫨️mutate-en1998-1/🦀️.rs',lambda l,x:l==f'        "{x["mk"]}" => (',lambda t,i:6),lines(S+'🧪️tests/🫨️mutate-en1998-1/🦀️.rs',lambda l,x:l==f'    "{x["mk"]}",'))
p=S+'🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio'; t=rd(p); nl=t.endswith('\n'); wr(p,t.rstrip('\n')+''.join(f'\nrecord {x["k"]} tag={x["tag"]}\nfield payload bytes' for x in F)+('\n' if nl else ''))
# 4 JSON registries
def walk(o,x):
    if isinstance(o,list):
        out=[]
        for v in o:
            out.append(walk(v,x))
            s=json.dumps(v,ensure_ascii=False)
            own=v if isinstance(v,str) else (v.get('mutationId') or v.get('id') or v.get('kind') or v.get('$ref') or '') if isinstance(v,dict) else ''
            if own==x['mk'] or own.endswith('/'+x['mk']+'/schema.json'): out.append(json.loads(ren(s,x).replace(folder(x['mk']),x['dir'])))
        return out
    return {k:walk(v,x) for k,v in o.items()} if isinstance(o,dict) else o
for p in(S+'🔮️oracles/🔣️.json',M+'🔣️.json'):
    d=json.loads(rd(p)); assert json.dumps(d,ensure_ascii=False,indent=2)+'\n'==rd(p),p; a=len(rd(p))
    for x in reversed(F): d=walk(d,x)
    wr(p,json.dumps(d,ensure_ascii=False,indent=2)+'\n'); print(p[-30:],len(rd(p))-a)
for v in('v1','v2'):
    p=f'{ROOT}/{NORM}🧪️tests/🧫️fixtures/📇️mutation-leaf-taxonomy-{v}/🔣️.json'; d=json.loads(rd(p)); R=d['rows']
    for x in F:
        m=next(r for r in R if r['artifact']=='🫨️en1998' and r['kind']==x['mk']); r=json.loads(ren(json.dumps(m,ensure_ascii=False),x)); r['module']=x['dir']; r['source']=EN+'🧬️schema/🧬️mutations/'+x['dir']+'/🦀️.rs'
        i=[i for i,q in enumerate(R) if q['artifact']=='🫨️en1998']; at=next((i for i in i if R[i]['kind']>x['k']),i[-1]+1); R.insert(at,r)
    wr(p,json.dumps(d,ensure_ascii=False,indent=2)+'\n')
p=f'{ROOT}/{NORM}🧪️tests/🧫️fixtures/🧭️payload-bindings/🧫️cases/🔣️.json'; m=re.search(r'"en1998": (\d+)',rd(p)); ed(p,(m[0],f'"en1998": {int(m[1])+len(F)}'))
p=f'{ROOT}/🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/📕️norm.json'; t=rd(p).split('\n'); u='https://json.schemas.assets.semio-tech.com/s/norm-eurocode/en1998/mutation/'
for x in F:
    l=f'    "{u}{x["k"]}/schema.json": "{NORM}🗿️artifacts/{EN}🧬️schema/🧬️mutations/{x["dir"]}/🧬️schema/🔣️.json",'; i=next(i for i,q in enumerate(t) if q.startswith('    "'+u) and q>l); t.insert(i,l)
wr(p,'\n'.join(t)); json.loads('\n'.join(t))
B=[x for x in F if x['t']=='buildings']; A=[x for x in F if x['t']=='assessments']; Z=[x for x in F if x['t']=='tieBeams']
rty=lambda x:x['ty'] if x['ty'] in('f64','String') else 'semio_s_artifact_norm_en1998_model::'+x['ty']
def lit(x,path=''): return {'f64':'0.0','String':'String::new()'}.get(x['ty']) or f'{path}{x["ty"]}::{up(x["default"])}'
# 5 rust model
p=S+'🧬️schema/📸️snapshot/🦀️.rs'; t=rd(p)
dec=lambda xs:''.join(f'    /// {x["doc"]}\n    pub {snake(x["f"])}: {x["ty"]},\n' for x in xs)
t=sub(t,'    pub nonstructural_gamma_a: f64,\n}\n','    pub nonstructural_gamma_a: f64,\n'+dec(B)+'}\n'); t=sub(t,'    pub analysis_method: AnalysisMethodChoice,\n}\n','    pub analysis_method: AnalysisMethodChoice,\n'+dec(A)+'}\n'); t=sub(t,'    pub displacement_limit: f64,\n}\n','    pub displacement_limit: f64,\n'+dec(Z)+'}\n')
m=re.search(r'/// 🔤 AnalysisMethodChoice\.\n(.*?)\n}\n\nimpl AnalysisMethodChoice \{.*?\n}\n',t,re.S); e=m[0]
n=e.replace('/// 🔤 AnalysisMethodChoice.','/// 🧊 Structural model behind the seismic action effects of a building (EN 1998-1 4.2.3.1, Table 4.1).').replace('AnalysisMethodChoice','StructuralModel')
n=re.sub(r'(pub enum StructuralModel \{\n).*?(\n\})',r'\1    Planar,\n    Spatial,\n    Unstated,\2',n,flags=re.S); n=re.sub(r'(match self \{\n).*?(\n        \})',r'\1            Self::Planar => "planar",\n            Self::Spatial => "spatial",\n            Self::Unstated => "unstated",\2',n,flags=re.S)
t=t.replace(e,e+'\n'+n)
k=t.count('            analysis_method: AnalysisMethodChoice::Derived,\n'); assert k==2
t=t.replace('            analysis_method: AnalysisMethodChoice::Derived,\n','            analysis_method: AnalysisMethodChoice::Derived,\n'+''.join(f'            {snake(x["f"])}: {lit(x)},\n' for x in A))
m=re.search(r'( +)nonstructural_gamma_a: [0-9.]+,\n',t); assert m and len(re.findall(r' nonstructural_gamma_a: [0-9.]+,\n',t))==1; t=t.replace(m[0],m[0]+''.join(f'{m[1]}{snake(x["f"])}: {lit(x)},\n' for x in B)); wr(p,t)
for p,rec,last,xs in((S+'🧬️schema/🔺️diff/🧱️rows/🏢️buildings/🦀️.rs','En1998BuildingPatch','nonstructural_gamma_a: f64',B),(S+'🧬️schema/🔺️diff/🧱️rows/🏭️assets/🦀️.rs','En1998AssessmentPatch','analysis_method: semio_s_artifact_norm_en1998_model::AnalysisMethodChoice',A)):
    t=rd(p).split('\n'); i=next(i for i,l in enumerate(t) if f'pub {rec} of ' in l); t[i]=sub(t[i],last,last+''.join(f', {snake(x["f"])}: {rty(x)}' for x in xs)); wr(p,'\n'.join(t))
for p in(S+'🧬️schema/🧪️tests/⚖️compliance/🦀️.rs',M+'🎲️demo-cases/🦀️.rs'):
    t=rd(p); q='semio_s_artifact_norm_en1998_model::'; c=0
    def grow(m):
        global c; c+=1; ind=m[1]; one='\n' not in m[0]
        return m[0]+(' ' if one else '')+(''.join(f'{snake(x["f"])}: {lit(x,q)}, ' for x in A).rstrip() if one else ''.join(f'{ind}{snake(x["f"])}: {lit(x,q)},\n' for x in A))
    t=t.replace('AnalysisMethodChoice::Derived });','AnalysisMethodChoice::Derived, '+', '.join(f'{snake(x["f"])}: {lit(x,q)}' for x in A)+' });')
    t=re.sub(r'([ ]*)analysis_method: [A-Za-z_0-9:]*AnalysisMethodChoice::\w+,(?! retrofit)(?:\n)?',grow,t) if 'En1998Assessment {' in t else t
    print(p[-24:],'literals',c); wr(p,t)
D=S+'🧬️schema/🔺️diff/🧱️rows/🏢️buildings/🦀️.rs'; t=rd(D).split('\n'); i=next(i for i,l in enumerate(t) if 'pub En1998TieBeamPatch of ' in l); t[i]=sub(t[i],'displacement_limit: f64','displacement_limit: f64, displacement_limit_source: String'); wr(D,'\n'.join(t))
for p in(M+'🎲️demo-cases/🦀️.rs',S+'🎬️scene/🧪️tests/🔬️unit/🦀️.rs'): 
    t,n=re.subn(r'(En1998TieBeam \{[^{}]*displacement_limit: [0-9.]+)( \})',r'\1, displacement_limit_source: String::new()\2',rd(p)); assert n==1,(p,n); wr(p,t)
# 6 sqlite
Q=S+'🚪️io/🪶️sqlite/📸️snapshot/'
def sql(t,table,xs):
    m=re.search(rf'CREATE TABLE {table} \(.*?\);',t); d=m[0]; i=re.search(r',[a-z0-9_]+_ieee754_bits INTEGER',d).start()
    d=d[:i]+''.join(f',{snake(x["f"])} '+({'f64':'REAL','String':'TEXT NOT NULL'}.get(x['ty']) or f"TEXT NOT NULL CHECK({snake(x['f'])} IN ("+','.join(f"'{o}'" for o in x['opts'])+'))') for x in xs)+d[i:]
    d=d[:-2]+''.join(f',{snake(x["f"])}_ieee754_bits INTEGER NOT NULL,{snake(x["f"])}_ieee754_class TEXT NOT NULL' for x in xs if x['ty']=='f64')+');'
    return t[:m.start()]+d+t[m.end():]
t=rd(Q+'🗄️.sql'); t=sql(t,'en1998_building',B); t=sql(t,'en1998_assessment',A); t=sql(t,'en1998_tie_beam',Z); wr(Q+'🗄️.sql',t)
p=Q+'🦀️.rs'; t=rd(p)
t=sub(t,'Cell::Real(b.nonstructural_gamma_a)],BUILDING','Cell::Real(b.nonstructural_gamma_a),Cell::Text(analysis_method_choice_text(b.analysis_method)),Cell::Text(b.structural_model.token())],BUILDING')
t=sub(t,'Cell::Text(analysis_method_choice_text(a.analysis_method))],ASSESSMENT','Cell::Text(analysis_method_choice_text(a.analysis_method)),Cell::Real(a.retrofit_chord_rotation_yield_rad),Cell::Real(a.retrofit_chord_rotation_ultimate_rad),Cell::Text(&a.retrofit_capacity_source)],ASSESSMENT')
t=sub(t,'nonstructural_gamma_a:b.real(33)?,','nonstructural_gamma_a:b.real(33)?,analysis_method:read_analysis_method_choice(b.text(34)?)?,structural_model:read_structural_model(b.text(35)?)?,')
t=sub(t,'analysis_method:read_analysis_method_choice(a.text(33)?)?}','analysis_method:read_analysis_method_choice(a.text(33)?)?,retrofit_chord_rotation_yield_rad:a.real(34)?,retrofit_chord_rotation_ultimate_rad:a.real(35)?,retrofit_capacity_source:reconstruct_text(control,a.text(36)?)?}')
l=next(l for l in t.split('\n') if l.startswith('fn read_analysis_method_choice')); t=t.replace(l,l+'\nfn read_structural_model(value:&str)->Result<StructuralModel, ValueError>{match value{"planar"=>Ok(StructuralModel::Planar),"spatial"=>Ok(StructuralModel::Spatial),"unstated"=>Ok(StructuralModel::Unstated),_=>Err(invalid("EN1998 unsupported structural model"))}}')
l=next(l for l in t.split('\n') if l.startswith('const ASSESSMENT:')); assert l.endswith('FloatColumn::Binary64(32)];'),l[-60:]; t=t.replace(l,l[:-2]+',FloatColumn::Binary64(34),FloatColumn::Binary64(35)];')
t=sub(t,'StiffnessBasis, En1998Site','StiffnessBasis, StructuralModel, En1998Site'); t=sub(t,'limit_state_text(a.limit_state),a.supported_building_id.as_str()]','limit_state_text(a.limit_state),a.supported_building_id.as_str(),analysis_method_choice_text(a.analysis_method),a.retrofit_capacity_source.as_str()]')
for q in('building','assessment'): t=sub(t,f'entities(database,"en1998_{q}",34',f'entities(database,"en1998_{q}",{34+len(B if q=="building" else A)}')
print('sqlite rust imports',[l[:400] for l in t.split('\n') if 'AnalysisMethodChoice' in l and l.startswith('use')],[l[:200] for l in t.split('\n') if 'supported_building_id' in l and 'bound' in l]); wr(p,t)
ed(p,('Cell::Real(a.displacement_limit)],TIE_BEAM','Cell::Real(a.displacement_limit),Cell::Text(&a.displacement_limit_source)],TIE_BEAM'),('displacement_limit:a.real(12)?}','displacement_limit:a.real(12)?,displacement_limit_source:reconstruct_text(control,a.text(13)?)?}'),('entities(database,"en1998_tie_beam",13','entities(database,"en1998_tie_beam",14'))
ed(p,('for text in [&a.id,&a.building_id,&a.storey_id,&a.column_id,&a.beam_id]{bound.repeated(text.len(),24)?;}}','for text in [&a.id,&a.building_id,&a.storey_id,&a.column_id,&a.beam_id]{bound.repeated(text.len(),24)?;}}'+''.join('for a in &self.%s{bound.add(8192)?;for text in [%s]{bound.repeated(text.len(),24)?;}}'%(l,','.join('&a.'+q for q in f)) for l,f in(('tie_beams',('id','foundation_a_id','foundation_b_id','displacement_limit_source')),('slopes',('id','governing_layer_id')),('isolation_systems',('id','bridge_id','building_id')),('pier_bases',('id','bridge_id','pier_id')),('critical_regions',('id','building_id','member_id'))))))
p=Q+'🟦️.ts'; ed(p,('a.displacementLimit],TIE_BEAM','a.displacementLimit,a.displacementLimitSource],TIE_BEAM'),('displacementLimit:readBinary64(a,12,TIE_BEAM)}','displacementLimit:readBinary64(a,12,TIE_BEAM),displacementLimitSource:artifactSqliteText(a,13)}'),('entities(tables[23]!,13,TIE_BEAM','entities(tables[23]!,14,TIE_BEAM'))
t=rd(p)
t=sub(t,'b.storeyStiffnessBasis,b.nonstructuralGammaA],BUILDING','b.storeyStiffnessBasis,b.nonstructuralGammaA,choice(b.analysisMethod,ANALYSIS_METHOD_CHOICES),choice(b.structuralModel,STRUCTURAL_MODELS)],BUILDING')
t=sub(t,'choice(a.analysisMethod,ANALYSIS_METHOD_CHOICES)],ASSESSMENT','choice(a.analysisMethod,ANALYSIS_METHOD_CHOICES),a.retrofitChordRotationYieldRad,a.retrofitChordRotationUltimateRad,a.retrofitCapacitySource],ASSESSMENT')
t=sub(t,'nonstructuralGammaA:readBinary64(b,33,BUILDING),','nonstructuralGammaA:readBinary64(b,33,BUILDING),analysisMethod:choice(artifactSqliteText(b,34),ANALYSIS_METHOD_CHOICES),structuralModel:choice(artifactSqliteText(b,35),STRUCTURAL_MODELS),')
t=sub(t,'analysisMethod:choice(artifactSqliteText(a,33),ANALYSIS_METHOD_CHOICES)}','analysisMethod:choice(artifactSqliteText(a,33),ANALYSIS_METHOD_CHOICES),retrofitChordRotationYieldRad:readBinary64(a,34,ASSESSMENT),retrofitChordRotationUltimateRad:readBinary64(a,35,ASSESSMENT),retrofitCapacitySource:artifactSqliteText(a,36)}')
l=next(l for l in t.split('\n') if l.startswith('const ANALYSIS_METHOD_CHOICES')); t=t.replace(l,l+'\nconst STRUCTURAL_MODELS:readonly StructuralModel[]=["planar","spatial","unstated"];')
l=next(l for l in t.split('\n') if l.startswith('const ASSESSMENT:')); t=t.replace(l,sub(l,',32]',',32,34,35]')); t=sub(t,'import type {CaseNumber,CaseRow,En1998Snapshot,','import type {CaseNumber,CaseRow,StructuralModel,En1998Snapshot,')
t=sub(t,'await entities(tables[2]!,34,BUILDING',f'await entities(tables[2]!,{34+len(B)},BUILDING'); t=sub(t,'await entities(tables[9]!,34,ASSESSMENT',f'await entities(tables[9]!,{34+len(A)},ASSESSMENT')
print('ts imports',[l[:300] for l in t.split('\n') if 'AnalysisMethodChoice' in l and 'import' in l]); wr(p,t)
enum=lambda i,x:f'Enumeration({i},&['+','.join(f'"{o}"' for o in x['opts'])+'])'
ed(Q+'🛂️admission/🦀️.rs',('Real(33)])?,BUILDING)?',f'Real(33),{enum(34,B[0])},{enum(35,B[1])}])?,BUILDING)?'),('"pushover","nlth"])])?,ASSESSMENT)?','"pushover","nlth"]),Real(31),Real(32),Text(33)])?,ASSESSMENT)?'))
ed(Q+'🛂️admission/🦀️.rs',('Real(8),Real(9)])?,TIE_BEAM)?','Real(8),Real(9),Text(10)])?,TIE_BEAM)?'))
p=Q+'🧪️tests/🧫️fixtures/📐️coverage.json'; ed(p,('"scalarWords": 221','"scalarWords": 223'))
p=Q+'🧪️tests/🧫️fixtures/🛂️choices.json'; ed(p,('    ["en1998_assessment", "analysis_method", ["derived", "lf", "mrs", "pushover", "nlth"]]','    ["en1998_building", "analysis_method", ["derived", "lf", "mrs", "pushover", "nlth"]],\n    ["en1998_building", "structural_model", ["planar", "spatial", "unstated"]],\n    ["en1998_assessment", "analysis_method", ["derived", "lf", "mrs", "pushover", "nlth"]]'))
# 7 labels
p=S+'✏️editor/🏷️field-meta/🦀️.rs'; t=rd(p)
row=lambda x:f'    ("{x["t"]}[].{x["f"]}", m!("{x["en"]}", "{x["de"]}"'+({'AnalysisMethodChoice':', choices ANALYSIS_METHOD_CHOICE','StructuralModel':', choices STRUCTURAL_MODEL'}.get(x['ty'],''))+')),\n'
l=re.search(r'    \("buildings\[\]\.storeyStiffnessRatio".*\n',t)[0]; t=t.replace(l,l+''.join(map(row,B))); l=re.search(r'    \("assessments\[\]\.analysisMethod".*\n',t)[0]; t=t.replace(l,l+''.join(map(row,A))); l=re.search(r'    \("tieBeams\[\]\.displacementLimit".*\n',t)[0]; t=t.replace(l,l+''.join(map(row,Z)))
m=re.search(r'const ANALYSIS_METHOD_CHOICE: .*?\n\];\n',t,re.S); t=t.replace(m[0],m[0]+'\nconst STRUCTURAL_MODEL: &[NormFieldChoice] = &[\n'+''.join(f'    NormFieldChoice {{ value: "{k}", label_en: "{a}", label_de: "{b}" }},\n' for k,(a,b) in SM.items())+'];\n'); wr(p,t)
# 8 documents
def fill(o):
    n=0
    if isinstance(o,list): return sum(map(fill,o))
    if not isinstance(o,dict): return 0
    n=sum(fill(v) for v in o.values())
    for hit,xs,full in(('storeyStiffnessBasis' in o and 'planWidthM' in o,B,isinstance(o.get('systems'),list)),('intermediateSteelAreaM2' in o and 'analysisMethod' in o and 'knowledgeLevel' in o,A,'id' in o),('displacementLimit' in o and 'steelDesignStrength' in o,Z,'id' in o)):
        if hit:
            for x in xs: o.setdefault(x['f'],x['default'] if full else None)
            n+=1
    return n
files=rows=0
def styled(t,d):
    for kw in(dict(indent=2),dict(separators=(',',':'))):
        for tail in('\n',''):
            if json.dumps(d,ensure_ascii=False,**kw)+tail==t: return kw,tail
for p in glob.glob(S+'**/*.json',recursive=True):
    t=rd(p)
    if '"storeyStiffnessBasis"' not in t and '"intermediateSteelAreaM2"' not in t and '"displacementLimit"' not in t or p in(SNAP,RT,DF): continue
    d=json.loads(t); kw,tail=styled(t,d); n=fill(d)
    if n: files+=1; rows+=n; wr(p,json.dumps(d,ensure_ascii=False,**kw)+tail)
ed(Q+'🧪️tests/🧫️fixtures/🔣️.json',('"displacementLimitSource": ""','"displacementLimitSource": "Statik, Abschnitt 4"'))
print('documents',files,'rows',rows)
for x in F:
    s=FX+folder(x['mk'])+'/✅apply/🔣️.'; g=FX+x['dir']+'/✅apply/🔣️.'; J=lambda q:json.loads(rd(s+q+'.json'))
    b,a,df,mu=J('before'),J('after'),J('diff'),J('mutation'); i=next(i for i,r in enumerate(b[x['t']]) if r['id']==mu['id'])
    a=json.loads(json.dumps(b)); a[x['t']][i][x['f']]=x['demo']
    pt=df[x['t']]['modified'][0]['patch']; assert pt[x['mf']] is not None; pt[x['mf']]=None; pt[x['f']]=x['demo']
    c=pas(x['k']); mu={'mutation':c[0].lower()+c[1:],'id':mu['id'],'new'+up(x['f']):x['demo']}
    for q,d in(('before',b),('after',a),('diff',df),('mutation',mu),('outcome',J('outcome'))): wr(g+q+'.json',json.dumps(d,ensure_ascii=False,indent=2)+'\n')
# 9 text examples
for p in glob.glob(S+'🖼️assets/**/🗣️.dsl.semio',recursive=True):
    out=[]; mode=None
    for l in rd(p).split('\n'):
        if l.startswith('buildings ['): mode=B; l=sub(l,'nonstructural-gamma-a:NUM]','nonstructural-gamma-a:NUM analysis-method:ENUM structural-model:ENUM]')
        elif l.startswith('assessments ['): mode=A; l=sub(l,'analysis-method:ENUM]','analysis-method:ENUM retrofit-chord-rotation-yield-rad:NUM retrofit-chord-rotation-ultimate-rad:NUM retrofit-capacity-source:TEXT]')
        elif l.startswith('tie-beams ['): mode=Z; l=sub(l,'displacement-limit:QTY]','displacement-limit:QTY displacement-limit-source:TEXT]')
        elif l.startswith('}'): mode=None
        elif mode is A and l.startswith('  '): l+=' 0 0 ""'
        elif mode is Z and l.startswith('  '): l+=' ""'
        elif mode is B and re.search(r'\] \S.* [0-9.]+$',l) and not l.startswith('   '): l+=' derived unstated'
        out.append(l)
    wr(p,'\n'.join(out))
# 10 labels of true zeros
LAB=[('Largest set-back as share of the plan dimension below','Größter Rücksprung als Anteil der darunterliegenden Grundrissabmessung'),('Area between plan outline and convex envelope per floor area','Fläche zwischen Grundriss und konvexer Hülle je Geschossfläche'),('Offset displacement of the bearing (permanent and half the thermal share)','Vorverschiebung des Lagers (ständiger und halber thermischer Anteil)'),('Offset displacement (permanent and half the thermal share)','Vorverschiebung (ständiger und halber thermischer Anteil)'),('Offset displacement d_o (permanent and half the thermal share)','Vorverschiebung d_o (ständiger und halber thermischer Anteil)'),('Bearing offset displacement (permanent and half the thermal share)','Vorverschiebung der Lager (ständiger und halber thermischer Anteil)')]
hits={}
for p in glob.glob(S+'🧬️schema/**/🔣️.json',recursive=True)+[S+'✏️editor/🏷️field-meta/🦀️.rs']:
    if '🧪️tests' in p: continue
    t=o=rd(p)
    for en,de in LAB:
        for l,z in((en,' (0 = none)'),(de,' (0 = keine)')):
            c=t.count(f'"{l}"'); hits[l]=hits.get(l,0)+c; t=t.replace(f'"{l}"',f'"{l}{z}"')
    if t!=o: wr(p,t)
print('labels',hits)
