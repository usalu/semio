import re
p='🦀️.rs'
s=open(p,encoding='utf-8').read()
DOF='semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemDof'
ATTR='#[value(skip_serializing_if = "Option::is_none", deserialize_with = "protocol::list_delta::supplied_value", deserialize_controlled_with = "protocol::list_delta::supplied_value_controlled", default_controlled = "protocol::list_delta::supplied_value_default", retire_with = "protocol::list_delta::supplied_value_retire")]'
V=[('Nodal',[('node_id','String'),('dof',DOF),('value','f64')]),
('MemberUdl',[('element_id','String'),('wx','f64'),('wy','f64'),('wz','f64')]),
('Area',[('pressure','f64'),('solid_id','String')]),
('Face',[('solid_id','String'),('face','usize'),('fx','f64'),('fy','f64'),('fz','f64')]),
('Point',[('solid_id','String'),('x','f64'),('y','f64'),('z','f64'),('fx','f64'),('fy','f64'),('fz','f64')]),
('Thermal',[('solid_id','String'),('delta_t','f64')]),
('MemberThermal',[('element_id','String'),('delta_t','f64')]),
('Prescribed',[('node_id','String'),('dof',DOF),('value','f64')])]
def names(f): return ', '.join(n for n,_ in f)
enum=''
for v,f in V:
    enum+='    #[value(rename_all = "camelCase")]\n    %s {\n'%v
    for n,t in f: enum+='        %s\n        %s: Option<%s>,\n'%(ATTR,n,t)
    enum+='    },\n'
absorb=''.join('            (Self::%s { %s }, Self::%s { %s }) => { %s },\n'%(v,names(f),v,', '.join('%s: next_%s'%(n,n) for n,_ in f),' '.join('*%s = next_%s.or_else(|| %s.take());'%(n,n,n) for n,_ in f)) for v,f in V)
inv=''.join('            (Self::%s { %s }, FemLoad::%s { %s, .. }) => Self::%s { %s },\n'%(v,names(f),v,', '.join('%s: base_%s'%(n,n) for n,_ in f),v,', '.join('%s: %s.as_ref().map(|_| base_%s.clone())'%(n,n,n) for n,_ in f)) for v,f in V)
empty=''.join('            Self::%s { %s } => %s,\n'%(v,names(f),' && '.join('%s.is_none()'%n for n,_ in f)) for v,f in V)
emptyfor=''.join('            FemLoad::%s { .. } => Self::%s { %s },\n'%(v,v,', '.join('%s: None'%n for n,_ in f)) for v,f in V)
repl=''.join('            FemLoad::%s { %s, .. } => Self::%s { %s },\n'%(v,names(f),v,', '.join('%s: Some(%s.clone())'%(n,n) for n,_ in f)) for v,f in V)
cand=''.join('            (Self::%s { %s }, FemLoad::%s { id, %s }) => Ok(FemLoad::%s { id: id.clone(), %s }),\n'%(v,names(f),v,', '.join('%s: base_%s'%(n,n) for n,_ in f),v,', '.join('%s: %s.clone().unwrap_or_else(|| base_%s.clone())'%(n,n,n) for n,_ in f)) for v,f in V)
a=s.index('pub enum Fem3dLoadPatch {')
b=s.index('impl RowPatch<FemLoadCase> for Fem3dLoadCasePatch')
new='''pub enum Fem3dLoadPatch {
'''+enum+'''}
impl RowPatch<FemLoad> for Fem3dLoadPatch {
    fn commit_into(&self, row: &mut FemLoad, _: ApplyCapability) -> Result<(), MutationApplyError> { *row = self.candidate(row)?; Ok(()) }
    fn absorb(&mut self, later: Self) { match (self, later) {
'''+absorb+'''        (current, next) => *current = next,
    } }
    fn inverse(&self, row: &FemLoad) -> Self { match (self, row) {
'''+inv+'''        _ => self.clone(),
    } }
    fn is_empty(&self) -> bool { match self {
'''+empty+'''    } }
}
impl Fem3dLoadPatch {
    /// ▶️ Starts an empty patch in the current load's admissible variant.
    pub fn empty_for(row: &FemLoad) -> Self { match row {
'''+emptyfor+'''    } }
    /// 🌍️ A replacement owns every field in the specified variant.
    pub fn replacement(row: &FemLoad) -> Self { match row {
'''+repl+'''    } }
    /// 🌎️ Reads sparse fields only when the current variant still matches.
    pub fn candidate(&self, row: &FemLoad) -> Result<FemLoad, MutationApplyError> { match (self, row) {
'''+cand+'''        _ => Err(MutationApplyError { code: "mutation.apply.variant-mismatch".into(), message: "Load field intent requires its original variant.".into(), target: vec![load_id(row).into()] }),
    } }
}

'''
s=s[:a]+new+s[b:]
# support patch
sp=''
names6=['tx','ty','tz','rx','ry','rz']
fields=''.join('    %s\n    pub spring_%s: Option<f64>,\n'%(ATTR,n) for n in names6)
s=s.replace('''    pub rz: Option<bool>,
}
impl RowPatch<FemSupport> for Fem3dSupportPatch {''','''    pub rz: Option<bool>,
'''+fields+'''}
impl RowPatch<FemSupport> for Fem3dSupportPatch {''',1)
s=s.replace('''        row.fixed = self.memberships(&row.fixed);
        Ok(())''','''        row.fixed = self.memberships(&row.fixed);
'''+''.join('        if let Some(value) = self.spring_%s { row.spring.%s = value; }\n'%(n,n) for n in names6)+'''        Ok(())''',1)
s=s.replace('''        self.rz = later.rz.or_else(|| self.rz.take());
    }''','''        self.rz = later.rz.or_else(|| self.rz.take());
'''+''.join('        self.spring_%s = later.spring_%s.or(self.spring_%s);\n'%(n,n,n) for n in names6)+'''    }''',1)
s=s.replace("rz: self.rz.map(|_| row.fixed.contains(&semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof::Rz)) } }","rz: self.rz.map(|_| row.fixed.contains(&semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof::Rz)), "+', '.join('spring_%s: self.spring_%s.map(|_| row.spring.%s)'%(n,n,n) for n in names6)+" } }",1)
s=s.replace("&& self.rz.is_none() }\n}\nimpl Fem3dSupportPatch","&& self.rz.is_none()"+''.join(' && self.spring_%s.is_none()'%n for n in names6)+" }\n}\nimpl Fem3dSupportPatch",1)
s=s.replace("pub fn replacement(row: &FemSupport) -> Self { Self { node_id: Some(row.node_id.clone()), fixed: Some(row.fixed.clone()), ..Default::default() } }","pub fn replacement(row: &FemSupport) -> Self { Self { node_id: Some(row.node_id.clone()), fixed: Some(row.fixed.clone()), "+', '.join('spring_%s: Some(row.spring.%s)'%(n,n) for n in names6)+", ..Default::default() } }",1)
s=s.replace("fixed: self.memberships(&base.fixed) }, spring: Default::default() }","fixed: self.memberships(&base.fixed), spring: semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSupportSpring { "+', '.join('%s: self.spring_%s.unwrap_or(base.spring.%s)'%(n,n,n) for n in names6)+" } } }",1)
open(p,'w',encoding='utf-8').write(s)
