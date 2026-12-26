import sys
NEW = sys.argv[1] == 'new'
def tree(): return [['g',[['h',[['b',None]]]]],['d',None]]
def clone(t): return [[i, None if c is None else clone(c)] for i,c in t]
def lineage(t,i):
    for n in t:
        if n[0]==i: return [i]
        if n[1] is not None:
            r=lineage(n[1],i)
            if r: return [n[0]]+r
    return None
def find(t,i):
    for n in t:
        if n[0]==i: return n
        if n[1] is not None:
            r=find(n[1],i)
            if r: return r
def container(t,p): return t if p is None else (find(t,p) or [None,None])[1]
def take(t,i):
    for k,n in enumerate(t):
        if n[0]==i: return t.pop(k)
        if n[1] is not None:
            r=take(n[1],i)
            if r: return r
def ids(t): return [x for i,c in t for x in [i]+(ids(c) if c is not None else [])]
def move_diff(t,i,parent,index):
    path=lineage(t,i); fp=path[-2] if len(path)>1 else None
    fi=[n[0] for n in container(t,fp)].index(i)
    c=container(t,parent); length=len(c) if c is not None else 0
    room=max(length-1,0) if parent==fp else length
    return [(i,(fp,fi),(parent,min(index,room)))]
def apply(moved,t):
    for i,(fp,fi),(tp,ti) in moved:
        c=container(t,fp); assert c is not None and fi<len(c) and c[fi][0]==i,'not at base'
        if NEW:
            chain=[] if tp is None else (lineage(t,tp) or [tp])
            movers={m[0] for m in moved}
            for x in reversed(chain):
                assert x!=i,'beneath itself'
                if x in movers: break
        else: assert tp is None or tp not in ids([find(t,i)]),'beneath itself'
    nxt=clone(t); pending={}
    order=sorted(moved,key=lambda m:-len(lineage(t,m[0]))) if NEW else moved
    for i,_,(tp,ti) in order:
        node=take(nxt,i); assert node,'carried by another moved layer'
        pending.setdefault(tp,[]).append((ti,node))
    while pending:
        before=len(pending); waiting={}
        for p,rows in pending.items():
            c=container(nxt,p)
            if c is None: waiting[p]=rows; continue
            n=len(c)+len(rows); slots=[None]*n
            for at,node in rows:
                assert at<n and slots[at] is None,'bad slot'; slots[at]=node
            rest=iter(c); c[:]=[s if s is not None else next(rest) for s in slots]
        assert len(waiting)<before,'no parent'; pending=waiting
    return nxt
def rank(ex,i): return i-sum(1 for e in ex if e<i)
def nth_free(ex,n):
    i=0
    while True:
        if i not in ex:
            if n==0: return i
            n-=1
        i+=1
def parts(moved):
    p={}
    for i,(fp,fi),(tp,ti) in moved:
        p.setdefault(fp,([],[]))[0].append((i,fi)); p.setdefault(tp,([],[]))[1].append((ti,i))
    return p
def absorb(first,second):
    L,R=parts(first),parts(second); leaving=[]; entering=[]
    for c in sorted(set(L)|set(R),key=lambda x:x or ''):
        er,ei=L.get(c,([],[])); lr,li=R.get(c,([],[]))
        om=sorted(a for a,_ in ei); lb=sorted(a for _,a in er); lm=sorted(a for _,a in lr); oa=sorted(a for a,_ in li)
        after=lambda m:nth_free(oa,rank(lm,m)); base=lambda m:nth_free(lb,rank(om,m))
        fi={k for _,k in ei}; gone={k for k,_ in lr}
        removed=list(er); inserted=[(after(at),k) for at,k in ei if k not in gone]
        removed+=[(k,base(m)) for k,m in lr if k not in fi]
        inserted+=li
        leaving+=[(c,k,a) for k,a in removed]; entering+=[(c,a,k) for a,k in inserted]
    moved=[]
    for c,at,k in entering:
        j=next((j for j,(_,i,_) in enumerate(leaving) if i==k),None)
        assert j is not None,'entering without leaving'
        fp,_,fr=leaving.pop(j); moved.append((k,(fp,fr),(c,at)))
    assert not leaving,'leftover leaving '+str(leaving)
    while True:
        for n,(i,(fp,fi),(tp,ti)) in enumerate(moved):
            if fp!=tp: continue
            o=[m for m in moved if m[0]!=i]
            lv=sum(1 for m in o if m[1][0]==fp and m[1][1]<fi); en=sum(1 for m in o if m[2][0]==fp and m[2][1]<ti)
            if fi+en==ti+lv: moved.pop(n); break
        else: return moved
def moves(t):
    return [move_diff(t,i,p,k) for i in ids(t) for p in (None,'g','h') if p!=i and (p is None or p not in ids([find(t,i)])) for k in range(4)]
import collections
fails=collections.Counter(); n=0; base=tree()
for f in moves(base):
    mid=apply(f,clone(base))
    for s in moves(mid):
        after=apply(s,mid); n+=1
        try:
            total=absorb(f,s); assert apply(total,base)==after,'sum differs'
            inv=[(i,t,fr) for i,fr,t in total]; assert apply(inv,after)==base,'inverse differs'
        except AssertionError as e: fails[str(e)[:60]]+=1
print(n,dict(fails))
