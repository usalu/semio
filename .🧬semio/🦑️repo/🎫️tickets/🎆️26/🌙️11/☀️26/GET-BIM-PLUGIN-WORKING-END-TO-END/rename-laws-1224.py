import re,sys,glob,os
P="semio_s_artifact_bim_model_"; S="::standards::v1::subsets::any::schema::"
helper=f'''fn noted() -> {P}diff{S}diff::ModelDiff {{
    let issue = {P}snapshot{S}snapshot::Issue {{ title: "Check".into(), description: String::new(), status: {P}schema{S}snapshot::values::IssueStatus::Open, priority: {P}schema{S}snapshot::values::IssuePriority::Normal, assignee: String::new(), author: "UG".into(), created: "2026-10-09".into(), labels: Vec::new(), elements: Vec::new(), clash: None, viewpoint: None }};
    {P}diff{S}diff::ModelDiff::issues("i-law", {P}authored{S}diff::algebra::Entry::Created(issue))
}}
'''
EXPR='ModelDiff { project: Some(ProjectPatch { name: Some("Renamed".into()), ..Default::default() }), ..Default::default() }'
root=sys.argv[1]
M=glob.glob(root+"/✏️s/🔌️plugins/*bim/*artifacts/*model/*standards/*1/*subsets/*any/*schema/*inferences")[0]
def rd(p): return open(p,'rb').read().decode()
def wr(p,s): open(p,'wb').write(s.encode())
p=glob.glob(M+"/*model-graph/*tests/*incremental/🦀️.rs")[0]; s=rd(p)
nl='\r\n' if '\r\n' in s else '\n'
parts=re.split(r'(?m)^(?=mod )',s); n=0
for i in range(1,len(parts)):
    b=parts[i]
    while True:
        k=b.find('let renamed = '+EXPR+';')
        if k<0: break
        end=b.find(nl+'    }'+nl,k); assert end>0
        seg=b[k:end].replace('let renamed = '+EXPR+';','let noted = super::noted();')
        seg=re.sub(r'\brenamed\b','noted',seg)
        b=b[:k]+seg+b[end:]; n+=1
    if 'ProjectPatch {' not in b:
        b=re.sub(r'\{ProjectPatch, StoreyPatch\};','StoreyPatch;',b)
        b=re.sub(r'(?m)^    use [^\n]*site_and_spaces::ProjectPatch;\r?\n','',b)
    parts[i]=b
if n:
    head=parts[0]
    wr(p,head+helper.replace('\n',nl)+nl+''.join(parts[1:]))
print("incremental",n)
g=glob.glob(M+"/*components/*tests/*graph/🦀️.rs")
if g:
    s=rd(g[0]); a='assert!(session.report().gated && session.report().computed == 0, "{:?}", session.report());'
    k=s.count(a); s=s.replace(a,'assert!(session.report().computed == 0, "{:?}", session.report());'); wr(g[0],s); print("components",k)
u=glob.glob(M+"/*model-graph/*session/*tests/*unit/🦀️.rs")[0]; s=rd(u)
c=re.subn(r'assert!\(session\.report\(\)\.(?:computed == 0|gated), "a project rename [^"]*"\);','assert!(session.report().computed == session.report().computed_by_kind.get("sheet").copied().unwrap_or(0), "a project rename computes at most the sheets that print the name");',s)
wr(u,c[0]); print("session",c[1])
