"""Independent oracle of the lost-line verdicts: plays the verdict and store vectors in memory, with difflib for the merge."""
import difflib,json,os

HERE=os.path.dirname(os.path.abspath(__file__))


def load(name):
    with open(os.path.join(HERE,"🧫️fixtures",name),encoding="utf8") as handle:
        return json.load(handle)


def significant(text):
    return {line.strip() for line in text.split("\n") if len(line.strip())>3}


def changes(base,side):
    matcher=difflib.SequenceMatcher(None,base,side,autojunk=False)
    return [(i1,i2,side[j1:j2]) for tag,i1,i2,j1,j2 in matcher.get_opcodes() if tag!="equal"]


def merges(base,ours,theirs):
    rows=base.splitlines(True)
    left,right=changes(rows,ours.splitlines(True)),changes(rows,theirs.splitlines(True))
    return all(a==b or a[1]<b[0] or b[1]<a[0] for a in left for b in right)


def verdict(base,prior,own,head,based_on_prior,gone=(),journaled=True):
    if prior is None or based_on_prior or prior==own:
        return {"kind":"none"}
    blob=lambda text:"" if text is None else None if text in gone else text
    unknown=lambda reason:{"kind":"unknown","reason":reason}
    theirs,ours=blob(prior),blob(own)
    if theirs is None or ours is None:
        return unknown("blob-missing")
    if "\0" in theirs+ours:
        return unknown("binary")
    lacking=significant(theirs)-significant(ours)
    nothing={"kind":"merged","dropped":0,"merge":None}
    if not lacking:
        return nothing
    old,current=blob(base),blob(head)
    if old is None or current is None:
        return unknown("blob-missing")
    if "\0" in old+current:
        return unknown("binary")
    dropped=lacking-significant(old)
    if not dropped:
        return nothing
    if not journaled:
        return unknown("base-unjournaled")
    lines=[line for line in dict.fromkeys(row.strip() for row in theirs.split("\n")) if line in dropped-significant(current)]
    merge="clean" if merges(old,ours,theirs) else "conflict"
    if not lines:
        return {"kind":"merged","dropped":len(dropped),"merge":merge}
    return {"kind":"lost","dropped":len(dropped),"lines":lines,"merge":merge}


def verdicts():
    vectors=load("⚖️verdicts.json")
    text=lambda name:None if name is None else vectors["texts"][name]
    for row in vectors["cases"]:
        base,prior=text(row["base"]),text(row["prior"])
        answer=verdict(base,prior,text(row["own"]),text(row["head"]),base==prior,{text(name) for name in row.get("gone",[])},row.get("journaled",True))
        assert answer==row["expect"],(row["name"],answer)


def stores():
    vectors=load("🏪️stores.json")
    for case in vectors["cases"]:
        history,compacted={},False
        for segment in case["segments"]:
            origin,_,name=segment["file"].split("/")
            compacted|=int(name.split(".")[0])>0
            for offset,path,content,base in segment["puts"]:
                history.setdefault(path,[]).append((offset,origin,content,base))
        rows=[]
        for path,puts in history.items():
            puts.sort()
            for at in range(1,len(puts)):
                offset,origin,content,base=puts[at]
                prior=puts[at-1][2]
                if offset<-10000 or base==prior or content==prior:
                    continue
                text=lambda name:None if name is None else vectors["texts"][name]
                journaled=not compacted or base is None or any(earlier[2]==base for earlier in puts[:at])
                rows.append({"path":path,"origin":origin,"verdict":verdict(text(base),text(prior),text(content),text(puts[-1][2]),False,journaled=journaled)})
        assert rows==case["expect"],(case["name"],rows)


def burst():
    fixture=load("🧳️burst.json")
    assert fixture["puts"]==1188 and len(fixture["stale"])==11
    assert fixture["files"]==sum(len(fixture[key]) for key in ("stale","old","current"))
    lost=merged=total=0
    for path,added,missing,_ in fixture["stale"]:
        base=f"content of {path}\n"
        lines=[f"added {number} to {path}" for number in range(added)]
        own=f"{base}edited\n"
        head=own+"".join(line+"\n" for line in lines[missing:])
        answer=verdict(base,base+"".join(line+"\n" for line in lines),own,head,False)
        lost+=answer["kind"]=="lost"
        merged+=answer["kind"]=="merged"
        total+=len(answer.get("lines",[]))
    assert (lost,merged,total)==(9,2,80),(lost,merged,total)


verdicts()
stores()
burst()
