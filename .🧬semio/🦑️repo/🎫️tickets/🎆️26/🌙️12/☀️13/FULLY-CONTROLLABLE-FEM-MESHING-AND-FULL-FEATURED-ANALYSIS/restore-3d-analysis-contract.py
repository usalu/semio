from pathlib import Path
import json,re
b=Path('✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧬️schema/🧬️mutations')
p=b/'🩹️change-mesh-size/🦀️.rs'; s=p.read_text(encoding='utf-8'); s=s.replace('    pub target: Option<FemMeshTarget>,','    #[dsl(statements, block)]\n    pub target: Option<FemMeshTarget>,'); p.write_text(s,encoding='utf-8')
base=json.loads((b/'🎛️update-analysis-settings/🔣️.json').read_text(encoding='utf-8'))
entries=[('🧩️create-mesh-size','CreateMeshSize','create-mesh-size','createMeshSize'),('🗑️delete-mesh-size','DeleteMeshSize','delete-mesh-size','deleteMeshSize'),('🩹️change-mesh-size','ChangeMeshSize','change-mesh-size','changeMeshSize'),('🩹️change-mesh-settings','ChangeMeshSettings','change-mesh-settings','changeMeshSettings'),('🩹️change-analysis-settings','ChangeAnalysisSettings','change-analysis-settings','changeAnalysisSettings')]
string={'type':'string'}; number={'type':'number'}; integer={'type':'integer','minimum':0}; boolean={'type':'boolean'}
target={'oneOf':[{'type':'object','additionalProperties':False,'required':['kind','id'],'properties':{'kind':{'const':kind},'id':string}} for kind in ('node','element','solid')]+[{'type':'object','additionalProperties':False,'required':['kind','at'],'properties':{'kind':{'const':'point'},'at':{'type':'array','items':number,'minItems':3,'maxItems':3}}}]}
meshsize={'type':'object','additionalProperties':False,'required':['id','target','size'],'properties':{'id':string,'target':target,'size':number,'radius':number}}
def obj(props): return {'type':'object','additionalProperties':False,'properties':props}
sizepatch=obj({'size':number,'radius':number,'clearRadius':boolean,'target':target,'pointX':number,'pointY':number,'pointZ':number})
analysisfields=['modalCount','bucklingCount','deformationScale','type','analysisType','geometricNonlinearity','maxIterations','tolerance']
# The production diff schema owns the exact analysis patch fields.
diff=b.parents[2]/'🌐️any/🧬️schema/🔺️diff/🦀️.rs'
def rust_fields(src,struct):
 block=re.search(r'pub struct '+struct+r'\s*\{(.*?)\n\}',src,re.S).group(1)
 out={}
 for name,typ in re.findall(r'pub\s+(\w+):\s*Option<([^>]+)>',block):
  camel=re.sub(r'_([a-z])',lambda m:m.group(1).upper(),name)
  out[camel]=boolean if typ=='bool' else integer if typ in ('usize','u32') else number if typ=='f64' else {'type':'string'}
 return out
analysis=obj(rust_fields(diff.read_text(encoding='utf-8'),'Fem3dAnalysisPatch'))
src=(b/'🩹️change-mesh-settings/🦀️.rs').read_text(encoding='utf-8'); patch=rust_fields(src,'Fem3dMeshSettingsPatch'); patch.update({'clearSize':boolean,'singularities':obj({**rust_fields(src,'Fem3dSingularityPatch'),'clearRadius':boolean}),'adaptive':obj(rust_fields(src,'Fem3dAdaptivePatch'))}); meshpatch=obj(patch)
fixtures={'🧩️create-mesh-size':{'mutation':'createMeshSize','meshSize':{'id':'local','target':{'kind':'point','at':[1,2,3]},'size':0.2}},'🗑️delete-mesh-size':{'mutation':'deleteMeshSize','id':'local'},'🩹️change-mesh-size':{'mutation':'changeMeshSize','id':'a','patch':{'size':0.2,'clearRadius':False}},'🩹️change-mesh-settings':{'mutation':'changeMeshSettings','patch':{'growthRate':1.6,'clearSize':False}},'🩹️change-analysis-settings':{'mutation':'changeAnalysisSettings','patch':{'modalCount':8}}}
for folder,variant,kind,tag in entries:
 d=b/folder; meta={**base,'owner':str(d).replace('\\','/'),'semanticKind':kind,'displayName':re.sub(r'(?<!^)(?=[A-Z])',' ',variant),'aggregateVariant':variant,'textOpcode':kind}; (d/'🔣️.json').write_text(json.dumps(meta,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
 props={'mutation':{'const':tag}}; required=['mutation']
 if kind=='create-mesh-size': props.update({'meshSize':meshsize,'index':integer}); required+=['meshSize']
 elif kind=='delete-mesh-size': props['id']=string; required+=['id']
 else:
  if kind=='change-mesh-size': props['id']=string; required+=['id']
  props['patch']={'change-mesh-size':sizepatch,'change-mesh-settings':meshpatch,'change-analysis-settings':analysis}[kind]; required+=['patch']
 schema={'$schema':'http://json-schema.org/draft-07/schema#','$id':f'https://json.schemas.assets.semio-tech.com/s/fem/3d/1/analysis/mutation/{kind}/schema.json','title':variant,'x-semio-inverse-rows':{'fixed':1},'type':'object','additionalProperties':False,'required':required,'properties':props}
 p=d/'🧬️schema/🔣️.json'; p.parent.mkdir(parents=True,exist_ok=True); p.write_text(json.dumps(schema,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
 p=d/'🧪️tests/🔣️mutation.json'; p.parent.mkdir(parents=True,exist_ok=True); p.write_text(json.dumps(fixtures[folder],ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
