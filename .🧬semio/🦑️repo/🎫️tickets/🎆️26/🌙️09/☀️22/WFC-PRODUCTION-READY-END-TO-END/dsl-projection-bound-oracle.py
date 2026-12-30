from pathlib import Path
import json, sqlite3
p=Path(__file__).with_name("dsl-projection-bound-cases.json")
fixture=json.loads(p.read_text()); db=sqlite3.connect(":memory:")
for row in fixture["cases"]:
    path=row.get("path",[]); op=row["operation"]; result=None
    if op=="map-view": result=1 if not path else (path[0]+1)*(fixture["wordBits"]+1)+1 if len(path)==1 else None
    elif op=="map-key": result=(row["index"]+1)*(fixture["wordBits"]+1) if not path else None
    elif op=="list-view": result=1 if not path else 2 if len(path)==1 else None
    elif op=="option-view": result=1 if path in ([],[0]) else 2 if path==[0,0] else None
    elif op=="ordinal": result=(row["index"]+1)*row["unit"]
    if "error" in row: assert result is None, row
    else:
        sql = """select case json_extract(?1,'$.operation')
          when 'map-view' then case json_array_length(json_extract(?1,'$.path')) when 0 then 1 else (json_extract(?1,'$.path[0]')+1)*(?2+1)+1 end
          when 'map-key' then (json_extract(?1,'$.index')+1)*(?2+1)
          when 'list-view' then json_array_length(json_extract(?1,'$.path'))+1
          when 'option-view' then case json_array_length(json_extract(?1,'$.path')) when 2 then 2 else 1 end
          when 'ordinal' then (json_extract(?1,'$.index')+1)*json_extract(?1,'$.unit') end"""
        independently = db.execute(sql,(json.dumps(row),fixture["wordBits"])).fetchone()[0]
        assert result==independently==row["expected"], (row,result,independently)
print(f"{len(fixture['cases'])} authored bound cases checked with SQLite JSON")
