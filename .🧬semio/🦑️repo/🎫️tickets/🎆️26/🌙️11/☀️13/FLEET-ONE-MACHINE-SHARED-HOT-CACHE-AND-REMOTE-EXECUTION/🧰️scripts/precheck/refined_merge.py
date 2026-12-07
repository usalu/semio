"""🐍️ The ticket copy of the refined three-way merge: byte-identical to `🧪️tests/🐍️oracle.py` of `🔁️replica/🔀️merge` (the oracle of the land's merge) except `merge_files`. Reference of the refined three-way merge (`mergeRefinedV1` of `🔁️replica/🔀️merge`): the same line merge, the same token refinement of the line groups both sides changed, written independently in Python. The ticket precheck imports `merge_refined` so the train and the land judge a merge alike; run as `python3 oracle.py <vectors.json>` it prints the outcome of every vector as JSON (the language-agnostic oracle of `🧫️fixtures/🔣️refined.json`)."""
import json,re,sys

BYTES_LIMIT=8*1024*1024
EDITS_LIMIT=4096
TOKEN_EDITS_LIMIT=1024


def lines_of(text):
    out=[];start=0
    while True:
        at=text.find("\n",start)
        if at==-1:break
        out.append(text[start:at+1]);start=at+1
    if start<len(text):out.append(text[start:])
    return out


def token_class(code):
    if code==32 or code==9:return 1
    if code==10:return 2
    if code>=128 or code==95 or 48<=code<=57 or 65<=code<=90 or 97<=code<=122:return 0
    return 3


def tokens_of(text):
    tokens=[];at=0
    while at<len(text):
        kind=token_class(ord(text[at]));end=at+1
        if kind in (0,1):
            while end<len(text) and token_class(ord(text[end]))==kind:end+=1
        tokens.append(text[at:end]);at=end
    return tokens


def hunks_of(a,b,limit):
    prefix=suffix=0
    while prefix<len(a) and prefix<len(b) and a[prefix]==b[prefix]:prefix+=1
    while suffix<len(a)-prefix and suffix<len(b)-prefix and a[len(a)-1-suffix]==b[len(b)-1-suffix]:suffix+=1
    n=len(a)-prefix-suffix;m=len(b)-prefix-suffix
    if n==0 and m==0:return []
    mx=n+m;offset=mx+1;v=[0]*(2*mx+3);trace=[];found=-1;d=0
    while d<=mx and d<=limit and found<0:
        k=-d
        while k<=d:
            if k==-d or (k!=d and v[offset+k-1]<v[offset+k+1]):x=v[offset+k+1]
            else:x=v[offset+k-1]+1
            y=x-k
            while x<n and y<m and a[prefix+x]==b[prefix+y]:x+=1;y+=1
            v[offset+k]=x
            if x>=n and y>=m:found=d;break
            k+=2
        trace.append(v[offset-d:offset+d+1]);d+=1
    if found<0:return None
    match=[-1]*n;x=n;y=m
    for d in range(found,0,-1):
        previous=trace[d-1];k=x-y
        down=k==-d or (k!=d and previous[k-1+d-1]<previous[k+1+d-1])
        key=k+1 if down else k-1
        px=previous[key+d-1];py=px-key;sx=px if down else px+1
        for i in range(sx,x):match[i]=py+(1 if down else 0)+(i-sx)
        x=px;y=py
    for i in range(x):match[i]=i
    hunks=[];i=0;j=0
    while True:
        si=i;sj=j
        while i<n and match[i]==-1:i+=1
        nj=match[i] if i<n else m
        if i>si or nj>sj:hunks.append((prefix+si,prefix+i,prefix+sj,prefix+nj))
        if i>=n:break
        i+=1;j=nj+1
    return hunks


HUNKS={}


def hunks_cached(a,b,limit):
    """🧠 `hunks_of` memoised by the content of both id sequences (the ids of a side are interned over a private copy of the base table, so equal text gives equal ids); the same base-to-stage diff is then computed once however many live versions it is merged onto."""
    from array import array
    import hashlib
    key=(hashlib.md5(array("q",a).tobytes()).digest(),hashlib.md5(array("q",b).tobytes()).digest(),limit)
    if key not in HUNKS:HUNKS[key]=hunks_of(a,b,limit)
    return HUNKS[key]


def intern(table,items):
    out=[]
    for item in items:
        if item not in table:table[item]=len(table)
        out.append(table[item])
    return out


def plan(base,ours,theirs):
    if len(base)>BYTES_LIMIT or len(ours)>BYTES_LIMIT or len(theirs)>BYTES_LIMIT:return "too-large"
    if "\0" in base or "\0" in ours or "\0" in theirs:return "binary"
    b,o,t=lines_of(base),lines_of(ours),lines_of(theirs);table={}
    bi=intern(table,b);left=hunks_cached(bi,intern(dict(table),o),EDITS_LIMIT);right=hunks_cached(bi,intern(dict(table),t),EDITS_LIMIT)
    if left is None or right is None:return "too-different"
    allh=sorted([(h,0) for h in left]+[(h,1) for h in right],key=lambda e:(e[0][0],e[0][1],e[1]));sides=[o,t];pieces=[];cursor=0;index=0
    while index<len(allh):
        group=[allh[index]];end=allh[index][0][1];index+=1
        while index<len(allh) and allh[index][0][0]<=end:
            group.append(allh[index]);end=max(end,allh[index][0][1]);index+=1
        start=group[0][0][0];pieces.append(b[cursor:start])
        def span(side):
            own=[h for h,s in group if s==side];first=own[0];last=own[-1]
            return sides[side][first[2]-(first[0]-start):last[3]+(end-last[1])]
        if len({s for _,s in group})==1:pieces.append(span(group[0][1]))
        else:
            mine=span(0);yours=span(1)
            pieces.append(mine if mine==yours else {"start":start,"end":end,"mine":mine,"yours":yours})
        cursor=end
    pieces.append(b[cursor:])
    return {"base":b,"pieces":pieces}


def merge_group(base,mine,yours):
    table={};b,o,t=tokens_of(base),tokens_of(mine),tokens_of(yours);bi=intern(table,b)
    left=hunks_of(bi,intern(table,o),TOKEN_EDITS_LIMIT);right=hunks_of(bi,intern(table,t),TOKEN_EDITS_LIMIT)
    if left is None or right is None:return None
    sides=[o,t];allh=sorted([(h,0) for h in left]+[(h,1) for h in right],key=lambda e:(e[0][0],e[0][1],e[1]));kept=[];last=[None,None]
    for member in allh:
        c,side=member;other=last[1-side]
        if other is not None:
            a=other[0]
            if a[0]==c[0] and a[1]==c[1] and "".join(sides[1-side][a[2]:a[3]])=="".join(sides[side][c[2]:c[3]]):
                last[side]=member;continue
            if c[0]<a[1] or (c[0]==a[1] and ((a[1]>a[0] and c[1]>c[0]) or (a[0]==a[1] and c[0]==c[1]))):return None
        last[side]=member;kept.append(member)
    out=[];cursor=0
    for h,side in kept:
        out+=b[cursor:h[0]]+sides[side][h[2]:h[3]];cursor=h[1]
    out+=b[cursor:]
    return "".join(out)


def merge_refined(base,ours,theirs,favour=False):
    """base, ours, theirs: bytes; `favour` takes `ours` for a group both sides changed in the same tokens (`mergeFavouringOursV1`); returns (outcome, merged bytes or None, refined, hunks)."""
    if ours==theirs or base==theirs:return "clean",ours,0,[]
    if base==ours:return "clean",theirs,0,[]
    p=plan(base.decode("latin1"),ours.decode("latin1"),theirs.decode("latin1"))
    if isinstance(p,str):return "conflict",None,0,[]
    parts=[];hunks=[];refined=0;written=0
    for piece in p["pieces"]:
        if isinstance(piece,list):parts.append("".join(piece));written+=len(piece);continue
        g=merge_group("".join(p["base"][piece["start"]:piece["end"]]),"".join(piece["mine"]),"".join(piece["yours"]))
        if g is None and favour:parts.append("".join(piece["mine"]));written+=len(piece["mine"])
        elif g is None:
            mine=piece["mine"];yours=piece["yours"];head=tail=0
            while head<len(mine) and head<len(yours) and mine[head]==yours[head]:head+=1
            while tail<len(mine)-head and tail<len(yours)-head and mine[len(mine)-1-tail]==yours[len(yours)-1-tail]:tail+=1
            hunks.append({"line":written+head+1,"ours":len(mine)-head-tail,"theirs":len(yours)-head-tail})
        else:refined+=1;parts.append(g);written+=line_count(g)
    if hunks:return "conflict",None,0,hunks
    return ("refined" if refined else "clean"),"".join(parts).encode("latin1"),refined,[]


def line_count(text):
    return text.count("\n")+(1 if text and not text.endswith("\n") else 0)


LAND_REFINED=True


def land_refines(log):
    """🪪️ Whether the land in force merges token-refined: true once WM1 (which brings `mergeRefinedV1` into the land's rebase) has a landed rc=0 line in the train log; before that the land still merges line-wise, so a refined outcome is a conflict there."""
    try:return re.search(r"^\S+ (DONE|END) WM1 rc=0",open(log).read(),re.M) is not None
    except OSError:return False


def merge_files(ours,base,theirs):
    """paths of three files; the merged bytes, or None when the merge conflicts: what the land's rebase in force would make of (staged, base, live)."""
    read=lambda p:open(p,"rb").read()
    outcome,merged,_,_=merge_refined(read(base),read(ours),read(theirs))
    return merged if outcome=="clean" or (outcome=="refined" and LAND_REFINED) else None


if __name__=="__main__":
    rows=[]
    for vector in json.load(open(sys.argv[1]))["vectors"]:
        triple=[vector[k].encode("utf8") for k in ("base","ours","theirs")]
        outcome,merged,refined,hunks=merge_refined(*triple)
        favoured=merge_refined(*triple,favour=True)[1]
        rows.append({"name":vector["name"],"outcome":outcome,"merged":None if merged is None else merged.decode("utf8"),"refined":refined,"hunks":hunks,"favoured":None if favoured is None else favoured.decode("utf8")})
    json.dump(rows,sys.stdout,ensure_ascii=False)
