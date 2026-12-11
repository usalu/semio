import sys,os,json,pickle,hashlib,datetime,collections
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import importlib.util
sp=importlib.util.spec_from_file_location('sen',os.path.join(os.path.dirname(os.path.abspath(__file__)),'stale-revert-sentinel.py'))
sen=importlib.util.module_from_spec(sp);sp.loader.exec_module(sen)
OUT=sys.argv[2]
hh,mm=map(int,sys.argv[1].split(':'));d=datetime.datetime.now().replace(hour=hh,minute=mm,second=0,microsecond=0)
since=int(d.timestamp()*1000)
ps=[r[0] for r in sen.db.execute('select distinct path from ev where ms>=? and org in (?,?,?,?)',(since,)+tuple(sorted(sen.FOUR)))]
cnt=collections.Counter();g1=[];g2=[]
for p in ps:
    res,why=sen.evaluate(p)
    if not res: cnt[why]+=1;continue
    E,C,T,F=res;f=sen.R+p;cur=sen.sha(f)
    if cur!=C:
        cnt['differs']+=1;g2.append(dict(path=p,E=E,C=C,T=T,F=F,cur=cur));continue
    tg=T[5]
    if not os.path.exists(sen.V+'blobs/'+tg[:2]+'/'+tg):
        cnt['blob-missing']+=1;g1.append(dict(path=p,E=E,C=C,T=T,F=F,cur=cur))
    else: cnt['ok']+=1
print(dict(cnt))
pickle.dump((g1,g2),open(OUT,'wb'))
