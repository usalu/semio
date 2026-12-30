import json, sqlite3
from pathlib import Path
rows=json.loads(Path(__file__).with_name("attachment-page-copy-vectors.json").read_text())
page=4096
for case in rows:
    size=case["size"]; source=bytes((i%251 for i in range(size))); first=[];second=[]; cursor=0; transient=0; visible=False; steps=0
    db=sqlite3.connect(":memory:");db.execute("create table turn(cursor integer, transient integer, visible integer, allocated integer, released integer)")
    while cursor<size:
        if case["cancelAfter"] is not None and steps==case["cancelAfter"]: break
        chunk=source[cursor:cursor+page];transient=len(chunk)
        assert transient<=page
        grant_copy=2*page;grant_alloc=2*page
        assert 2*len(chunk)<=grant_copy and 2*len(chunk)<=grant_alloc
        first.append(bytes(chunk));second.append(bytes(chunk));cursor+=len(chunk);steps+=1
        db.execute("insert into turn values(?,?,?,?,?)",(cursor,transient,0,2*len(chunk),0));transient=0
    if cursor==size and case["cancelAfter"] is None:
        visible=True; assert b"".join(first)==source and b"".join(second)==source
    else:
        while first or second:
            a=first.pop() if first else b"";b=second.pop() if second else b""
            assert len(a)+len(b)<=2*page
            db.execute("insert into turn values(?,?,?,?,?)",(cursor,0,0,0,len(a)+len(b)))
        assert not visible and not first and not second
    assert db.execute("select count(*) from turn where transient>? or (visible=1 and cursor<?)",(page,size)).fetchone()[0]==0
    if not visible: assert db.execute("select coalesce(sum(allocated-released),0) from turn").fetchone()[0]==0
    db.close()
print("six paid-page model cases passed")
