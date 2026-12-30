import re,sys,json,pathlib
S=pathlib.Path(sys.argv[1])
SIGNED=set('''centre_of_mass_x_m centre_of_mass_y_m centre_of_stiffness_x_m centre_of_stiffness_y_m drift_x_m drift_y_m wall_direction_rad wall_start_x_m wall_start_y_m
overturning_base_x_m overturning_base_y_m bearing_offset_displacement_m chord_rotation_demand_rad axial_force_n shear_force_demand_n liq_water_depth_m bearing_axial_n bearing_shear_n bearing_moment_nm pile_head_shear_n
scale_factor x_m y_m axial_load_n offset_displacement_m relative_displacement x y z yaw circle_centre_x circle_centre_z'''.split())
t=(S/'🧬️schema/📸️snapshot/🦀️.rs').read_text(encoding='utf8')
out={}
for name,body in re.findall(r'pub struct (En1998\w+) \{\n(.*?)\n\}',t,re.S):
    f=re.findall(r'^    pub (\w+): f64,',body,re.M)
    if f: out[name]=f
schema=json.loads((S/'🧬️schema/📸️snapshot/🔣️.json').read_text(encoding='utf8'))['$defs']
camel=lambda s: re.sub(r'_(.)',lambda m:m[1].upper(),s)
res={}
for n,fs in out.items():
    p=schema[n]['properties']; nums={k for k,q in p.items() if q.get('type')=='number'}
    assert nums=={camel(f) for f in fs},(n,nums^{camel(f) for f in fs})
    own=[f for f in fs if not any(k in p[camel(f)] for k in('minimum','maximum','exclusiveMinimum','exclusiveMaximum'))]
    if own: res[n]={'notNegative':[f for f in own if f not in SIGNED],'signed':[f for f in own if f in SIGNED]}
json.dump(res,open(sys.argv[2],'w'),indent=1)
print(len(res),sum(len(v['notNegative']) for v in res.values()),sum(len(v['signed']) for v in res.values()))
