from pathlib import Path
base=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts')
suffix='🏅️standards/🔖️1/🪆️subsets/✳️any'
a=base/'🏛️en1992'/suffix
b=base/'🔩️en1993'/suffix
io=Path('🚪️io/🪶️sqlite/📸️snapshot')
def edit(p, fn):
 s=p.read_text(); t=fn(s); assert s!=t,p; p.write_text(t)
def rep(s,a,b):
 assert a in s,a; return s.replace(a,b,1)
sql=(a/io/'🗄️.sql').read_text(); case_sql=sql[sql.index('CREATE TABLE en1992_case ('):sql.index('CREATE TABLE en1992_opening (')].replace('en1992','en1993')
edit(b/io/'🗄️.sql',lambda s:s+'\n'+case_sql)
r92=(a/io/'🦀️.rs').read_text()
writer=r92[r92.index('  for(n,k)in s.cases'):r92.index('\n Ok(())',r92.index('  for(n,k)in s.cases'))].replace('en1992','en1993').replace('s.cases','self.cases')
reader=r92[r92.index('  let mut cases=Vec::new();'):r92.index('\n  let result=',r92.index('  let mut cases=Vec::new();'))]
def rust(s):
 s=rep(s,'const TABLE_COUNT: usize = 44;','const TABLE_COUNT: usize = 47;\nconst CASE_NUMBER:&[FloatColumn]=&[FloatColumn::Binary64(4)];\nuse semio_s_plugin_norm_compliance::design_case::{CaseRow,CaseNumber,CaseText};')
 s=rep(s,'MATERIAL_DUCTILITY)?;}Ok(())','MATERIAL_DUCTILITY)?;}\n'+writer+'\nOk(())')
 s=rep(s,'let material_ductility_rows=entities(d,"en1993_material_ductility",7,MATERIAL_DUCTILITY,c)?;','let material_ductility_rows=entities(d,"en1993_material_ductility",7,MATERIAL_DUCTILITY,c)?;\n  let case_rows=entities(d,"en1993_case",7,&[],c)?;let mut case_numbers=groups(entities(d,"en1993_case_number",5,CASE_NUMBER,c)?,&case_rows,c)?;let mut case_texts=groups(entities(d,"en1993_case_text",5,&[],c)?,&case_rows,c)?;')
 s=rep(s,'  c.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,1,1)?;Ok(Self{annex,',reader+'\n  c.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,1,1)?;Ok(Self{cases,annex,')
 s=s.replace('self.material_ductility.len()]{','self.material_ductility.len(),self.cases.len()]{')
 s=rep(s,'  c.checkpoint(SqliteSnapshotPhase::EncodeNative,0,rows)?;','  for v in &self.cases{add(v.numbers.len())?;add(v.texts.len())?;}\n  c.checkpoint(SqliteSnapshotPhase::EncodeNative,0,rows)?;')
 s=rep(s,'}b.finish()','}for v in &self.cases{admit_strings(&mut b,&[&v.id,&v.label_en,&v.label_de,&v.entry_id],8192)?;admit_rows(&mut b,&mut rows,v.numbers.len())?;admit_rows(&mut b,&mut rows,v.texts.len())?;for a in &v.numbers{admit_strings(&mut b,&[&a.id],8192)?;}for a in &v.texts{admit_strings(&mut b,&[&a.id,&a.value],8192)?;}}b.finish()')
 return s
edit(b/io/'🦀️.rs',rust)
def adm(s):
 s=rep(s,'chain(30..=36)','chain(30..=37)')
 s=rep(s,'(16,7)]','(16,7),(37,4),(37,5)]')
 s=rep(s,'}Ok(())\n}\n/// 🛂️ Forty-four','}\n for(index,v)in n::list(n::field(root,37)?)?.iter().enumerate(){let v=n::record(v)?;let parent=n::entity(out,"en1993_case",1,index,&n::cells(v,[Text(0),Text(1),Text(2),Text(3)])?,&[])?;for(i,a)in n::list(n::field(v,4)?)?.iter().enumerate(){n::entity(out,"en1993_case_number",parent,i,&n::cells(n::record(a)?,[Text(0),Real(1)])?,CASE_NUMBER)?;}for(i,a)in n::list(n::field(v,5)?)?.iter().enumerate(){n::entity(out,"en1993_case_text",parent,i,&n::cells(n::record(a)?,[Text(0),Text(1)])?,&[])?;}}Ok(())\n}\n/// 🛂️ Forty-seven')
 return s
edit(b/io/'🛂️admission/🦀️.rs',adm)
t92=(a/io/'🟦️.ts').read_text(); types=t92[t92.index('export type En1992SqliteCaseNumber'):t92.index('export type En1992SqlitePlacement')].replace('En1992','En1993'); write=t92[t92.index(' for(let n=0;n<s.cases.length'):t92.index(' return out.finish();')].replace('en1992','en1993'); read=t92[t92.index(' const caseRows=await entities(t[18]'):t92.index('\n const placements:',t92.index(' const caseRows=await entities(t[18]'))].replace('t[18]','t[44]').replace('t[19]','t[45]').replace('t[20]','t[46]').replace('En1992','En1993')
def ts(s):
 s=rep(s,'export type En1993SqliteSnapshot=',types+'const CASE_NUMBER:readonly Ieee754Column[]=[{index:4,width:64}];\nexport type En1993SqliteSnapshot=')
 s=rep(s,'fastenedJoints:En1993SqliteFastenedJoint[];reliabilityClass','fastenedJoints:En1993SqliteFastenedJoint[];cases:En1993SqliteCase[];reliabilityClass')
 s=rep(s,'"materialDuctility","fastenedJoints"]','"materialDuctility","fastenedJoints","cases"]')
 s=rep(s,'s.jointPlates,s.foundationBlocks])collection(v)','s.jointPlates,s.foundationBlocks,s.cases])collection(v)')
 s=rep(s,' return out.finish();',write+' return out.finish();')
 s=rep(s,'fastenedJoints:[],reliabilityClass:', 'fastenedJoints:[],cases:[],reliabilityClass:')
 s=rep(s,' await artifactSqliteCheckpoint(o,"reconstructSnapshot",1,1);return result;',read+'\n result.cases=cases;\n await artifactSqliteCheckpoint(o,"reconstructSnapshot",1,1);return result;')
 return s
edit(b/io/'🟦️.ts',ts)
def wrapper(s):
 s=rep(s,'    pub fastened_joints: Vec<FastenedJoint>,','    pub fastened_joints: Vec<FastenedJoint>,\n    #[dsl(table)]\n    #[state(artifact)]\n    pub cases: Vec<semio_s_plugin_norm_compliance::design_case::CaseRow>,')
 s=rep(s,'            fastened_joints: self.fastened_joints.clone(),','            fastened_joints: self.fastened_joints.clone(),\n            cases: self.cases.clone(),')
 s=rep(s,'            fastened_joints: snapshot.fastened_joints,','            fastened_joints: snapshot.fastened_joints,\n            cases: snapshot.cases,')
 return s
edit(b/'🧬️schema/🦀️.rs',wrapper)
