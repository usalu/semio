import re,os,sys
V='️'
base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff'
src=open(base+'/🦀️.rs',encoding='utf8').read()
groups=[('🏢'+V+'gravity','gravity',['FloorArea','SelfWeightElement','LoadDispersal','RotatingMachine']),
('🌬'+V+'atmospheric','atmospheric',['RoofArea','RoofSurface','Placement','WindFace','WindBridge','DynamicElement','SnowGuard','ThermalSection']),
('💥'+V+'accidental','accidental',['AccidentalCase','ImpactAction','InternalExplosion','HelicopterLanding','TieRun','FallingLoad','SupportCollision','LocalFire','DustExplosion']),
('🌉'+V+'traffic','traffic',['BridgeLane','SpecialVehicle','Footbridge','RailDynamic','DerailmentCase','RailLoadGroup','RailDerailment','FatigueModel']),
('🏗'+V+'execution','execution',['ConstructionStage','ConstructionLoad','ExecutionImperfection','CraneHoist','BulkSolid'])]
start=src.index('//#region 🔖️Rows\n')+len('//#region 🔖️Rows\n')
end=src.index('//#endregion 🔖️Rows')
body=src[start:end].strip('\n')
blocks=re.split(r'\n\n(?=\S)',body)
owner={t:g for g in groups for t in g[2]}
out={g[1]:[] for g in groups}
for b in blocks:
    m=re.search(r'`(\w+)`',b) or re.search(r'model::(\w+)',b)
    t=m.group(1)
    out[owner[t][1]].append(b)
assert sum(len(v) for v in out.values())==len(blocks)
hdr='''//! 🧱️ EN 1991 diff rows ({slug}): the sparse field patch, key extractor and keyed row delta of {n} document row lists.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

'''
man=open(base.replace('🏋️en1991','🔩️en1993')+'/🧱️rows/🧑️members/📦️packages/🦀️rust/Cargo.toml',encoding='utf8').read().replace('en1993','en1991').replace('EN 1993','EN 1991').replace('(members)','(%s)')
for folder,slug,types in groups:
    d=f'{base}/🧱️rows/{folder}'
    os.makedirs(d+'/📦️packages/🦀️rust',exist_ok=True)
    open(d+'/🦀️.rs','w',encoding='utf8').write(hdr.format(slug=slug,n=len(types))+'\n\n'.join(out[slug])+'\n')
    open(d+'/📦️packages/🦀️rust/Cargo.toml','w',encoding='utf8').write(man.replace('rows-members','rows-'+slug)%slug if '%s' in man else man)
new=src[:start]+'\n//#region 🧱️RowGroups\n'+''.join(f'pub use semio_s_artifact_norm_en1991_diff_rows_{g[1]}::*;\n' for g in groups)+'//#endregion 🧱️RowGroups\n\n'+src[end:]
open(base+'/🦀️.rs','w',encoding='utf8').write(new)
print({k:len(v) for k,v in out.items()})
