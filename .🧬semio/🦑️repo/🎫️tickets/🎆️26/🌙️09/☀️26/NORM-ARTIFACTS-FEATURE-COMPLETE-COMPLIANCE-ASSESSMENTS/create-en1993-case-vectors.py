import copy,json,pathlib,re
root=next(p.parent for p in pathlib.Path(__file__).resolve().parents if p.name=='.🧬semio');b=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any';fixtures=b/'🧪️tests/🧫️fixtures/🧬️mutations';sample=fixtures/'🌍️change-annex/✅apply';load=lambda p:json.loads(p.read_text());base=load(sample/'🔣️.before.json');empty=load(sample/'🔣️.diff.json');empty['annex']=None
row={'id':'case-angle','labelEn':'Angle','labelDe':'Winkel','entryId':'C93-33','numbers':[{'id':'angle_one_leg_d0','value':0.022}],'texts':[{'id':'angle_one_leg_basis','value':'unconfirmed'}]};newrow={'id':'case-angle-2','labelEn':'Angle two','labelDe':'Winkel zwei','entryId':'C93-33','numbers':[{'id':'angle_one_leg_d0','value':0.024}],'texts':[{'id':'angle_one_leg_basis','value':'unconfirmed'}]};base['cases']=[row]
scenarios=[('➕️insert-case',{'mutation':'insertCase','index':99,'case':newrow}),('➖️remove-case',{'mutation':'removeCase','id':'case-angle'}),('🔢️change-case-number',{'mutation':'changeCaseNumber','caseId':'case-angle','key':'angle_one_leg_d0','value':0.024}),('🔤️change-case-text',{'mutation':'changeCaseText','caseId':'case-angle','key':'angle_one_leg_basis','value':'confirmed'}),('🏷️change-case-label-en',{'mutation':'changeCaseLabelEn','caseId':'case-angle','newValue':'Revised angle'}),('🏷️change-case-label-de',{'mutation':'changeCaseLabelDe','caseId':'case-angle','newValue':'Winkel geändert'}),('📇️change-case-entry-id',{'mutation':'changeCaseEntryId','caseId':'case-angle','newValue':'C93-32'})]
for directory,mutation in scenarios:
 before=copy.deepcopy(base);after=copy.deepcopy(base);diff=copy.deepcopy(empty);delta=diff['cases'];kind=mutation['mutation'];blank=lambda:{'removed':[],'inserted':[],'moved':[],'modified':[]}
 if kind=='insertCase':after['cases'].append(copy.deepcopy(newrow));delta['inserted']=[{'index':1,'row':copy.deepcopy(newrow)}]
 elif kind=='removeCase':after['cases']=[];delta['removed']=[{'id':'case-angle','index':0}]
 else:
  patch={'labelEn':None,'labelDe':None,'entryId':None,'numbers':blank(),'texts':blank()};delta['modified']=[{'id':'case-angle','patch':patch}]
  if kind in ('changeCaseNumber','changeCaseText'):
   slot='numbers' if kind=='changeCaseNumber' else 'texts';after['cases'][0][slot][0]['value']=mutation['value'];patch[slot]['modified']=[{'id':mutation['key'],'patch':{'value':mutation['value']}}]
  else:
   key={'changeCaseLabelEn':'labelEn','changeCaseLabelDe':'labelDe','changeCaseEntryId':'entryId'}[kind];after['cases'][0][key]=mutation['newValue'];patch[key]=mutation['newValue']
 target=fixtures/directory/'✅apply';target.mkdir(parents=True,exist_ok=True)
 for name,value in [('before',before),('mutation',{kind[0].upper()+kind[1:]:{k:v for k,v in mutation.items() if k!='mutation'}}),('after',after),('diff',diff),('outcome',{'status':'applied'})]: (target/f'🔣️.{name}.json').write_text(json.dumps(value,ensure_ascii=False,indent=2)+'\n')
p=b/'🔮️oracles/🔣️.json';d=load(p);catalogue=d['mutationCatalogs'][0];roster=re.search(r'pub const KINDS:\s*&\[&str\]\s*=\s*&\[(.*?)\];',(b/'🧬️schema/🧬️mutations/🦀️.rs').read_text(),re.S);kinds=re.findall(r'"([^"]+)"',roster.group(1));vectors={x['mutationId']:x for x in catalogue['vectors']}
for directory,mutation in scenarios:
 kind=re.sub(r'(?<!^)(?=[A-Z])','-',mutation['mutation']).lower();vectors[kind]={'mutationId':kind,'sourceMutationDirectoryName':directory,'mutationDirectoryName':directory,'scenarios':[{'id':'apply','directoryName':'✅apply'}]}
assert set(kinds)==set(vectors),(set(kinds)-set(vectors),set(vectors)-set(kinds));catalogue['kinds']=kinds;catalogue['vectors']=[vectors[k] for k in kinds];p.write_text(json.dumps(d,ensure_ascii=False,indent=2)+'\n')
