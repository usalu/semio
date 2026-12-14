#!/usr/bin/env python3
"""⚖️ Independent oracle of the `manifestJudged` vectors: folds the events of every case with and without the verdicts and checks the stated numbers with the standard library only (shares no code with the Rust engine)."""
import json,os,sys
M64=(1<<64)-1
def mix(path):
    h=0xcbf29ce484222325
    for b in path.encode():
        h^=b;h=(h*0x100000001b3)&M64
    h^=h>>33;h=(h*0xff51afd7ed558ccd)&M64
    return h^(h>>33)
def counts(path):
    return not path.startswith('.git/objects/') and not path.startswith('.cache/f/')
def fold(events):
    heads={}
    for e in events:
        if e['path'] not in heads or e['hlc']>heads[e['path']][0]:heads[e['path']]=(e['hlc'],e['live'])
    return heads
def figures(heads):
    rows=0;digest=0
    for path,(_,live) in heads.items():
        if live and counts(path):rows+=1;digest^=mix(path)
    return rows,'%016x'%digest
def judge(events):
    plain=fold(events);local=fold([e for e in events if not e['dropped']])
    missing=extra=0;digest=0
    for path,(hlc,live) in fold([e for e in events if e['dropped']]).items():
        if not counts(path):continue
        head=local.get(path)
        if head is not None and not hlc>head[0]:continue
        stands=head is not None and head[1]
        if live==stands:continue
        if live:missing+=1
        else:extra+=1
        digest^=mix(path)
    return plain,local,missing,extra,'%016x'%digest
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE=os.path.join(HERE,'🧫️fixtures','⚖️judged.json')
def main(path=FIXTURE,write=False):
    data=json.load(open(path))
    bad=0
    for case in data['cases']:
        plain,local,missing,extra,digest=judge(case['events'])
        rows_p,digest_p=figures(plain);rows_l,digest_l=figures(local)
        got={'rows':rows_l,'digest':digest_l,'missing':missing,'extra':extra,'judged':digest,'foldRows':rows_p,'foldDigest':digest_p}
        assert rows_l+missing-extra==rows_p and '%016x'%(int(digest_l,16)^int(digest,16))==digest_p,case['name']
        if write:case['expect']=got
        elif case['expect']!=got:print('MISMATCH',case['name'],got,case['expect']);bad+=1
    if write:json.dump(data,open(path,'w'),ensure_ascii=False,indent=1)
    print('cases',len(data['cases']),'mismatches',bad)
    return bad
if __name__=='__main__':sys.exit(1 if main(*( [sys.argv[1],len(sys.argv)>2 and sys.argv[2]=='write'] if len(sys.argv)>1 else [] )) else 0)
