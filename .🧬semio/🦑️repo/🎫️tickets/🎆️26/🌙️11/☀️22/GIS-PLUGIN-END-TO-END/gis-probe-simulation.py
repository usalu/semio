#!/usr/bin/env python3
import base64, contextlib, hashlib, io, json, queue, runpy, shutil, sys
from unittest.mock import patch
from pathlib import Path

folder=Path(__file__).parent

class FakeHost:
    def __init__(self,*args,**kwargs):
        self.states={}; self.messages=queue.Queue(); self.stdin=self; self.stdout=self; self.stderr=kwargs["stderr"]
    def write(self,line):
        msg=json.loads(line)
        if "id" not in msg: return len(line)
        method=msg["method"]
        if method=="initialize": result={"serverInfo":{"name":"fake"}}
        else:
            params=msg["params"]; name=params["name"]; args=params["arguments"]; aid=args.get("artifactId","")
            print(json.dumps({"call":name,"args":args}),file=self.stderr,flush=True)
            if name=="artifact_create": self.states[aid]=0; value={"status":"SUCCEEDED","artifactId":aid,"kind":args["kind"]}
            elif name=="artifact_open": value={"artifactId":aid,"artifactKind":"s.gis."+aid.removeprefix("probe-"),"revision":None}
            elif name=="artifact_snapshot":
                pack=str(self.states[aid]).encode(); spr=b"x"
                value={"artifactId":aid,"packBytes":len(pack),"sprBytes":len(spr),"untrusted":{"content":{"packBase64":base64.b64encode(pack).decode(),"sprBase64":base64.b64encode(spr).decode()},"provenance":{"artifactId":aid,"artifactKind":"s.gis."+aid.removeprefix("probe-"),"revision":{"contentSha256":hashlib.sha256(pack+spr).hexdigest()}}}}
            elif name=="artifact_validate": value={"validation":"canonical-pair","valid":True}
            elif name=="artifact_export":
                positions=[{"label":"Existing"}]+([{"label":"GIS MCP Probe"}] if self.states[aid] else [])
                data=json.dumps({"positions":positions,"routes":[],"regions":[]}).encode()
                value={"artifactId":aid,"format":args.get("format","other:out"),"contentBytes":len(data),"untrusted":{"content":{"contentBase64":base64.b64encode(data).decode()}}}
            elif name=="inference_list": value={"declared":[]}
            elif name=="capabilities_search": value={"results":[{"artifactKind":args["artifactKind"],"id":"gis.editor.cmd."+args["query"]}]}
            elif name=="action_invoke":
                aid=args["target"]["artifactRef"]; self.states[aid]=1; value={"status":"SUCCEEDED","undoToken":aid}
            elif name=="history_undo": self.states[args["undoToken"]]=0; value={"members":1}
            elif name=="history_redo": self.states[args["undoToken"]]=1; value={"members":1}
            else: raise ValueError(name)
            result={"structuredContent":value}
        self.messages.put(json.dumps({"jsonrpc":"2.0","id":msg["id"],"result":result}))
        return len(line)
    def flush(self): pass
    def __iter__(self):
        while True:
            value=self.messages.get()
            if value is None: return
            yield value
    def terminate(self): self.messages.put(None)
    def wait(self,timeout=None): return 0
    def poll(self): return None

def check(option):
    probe=folder/"gis-isolated-probe.py"
    output=io.StringIO(); argv=[str(probe),"dummy-model","--total-seconds","30","--stage-seconds","5",option]
    with patch("sys.argv",argv), patch("subprocess.Popen",FakeHost), contextlib.redirect_stdout(output):
        try: runpy.run_path(str(probe),run_name="__main__")
        except SystemExit as error:
            if error.code: raise
    rows=[json.loads(line) for line in output.getvalue().splitlines() if line.startswith("{")]
    summary=next(row for row in rows if "summary" in row)
    path=Path(summary["diagnostics"])
    try:
        calls=[json.loads(line) for line in path.read_text().splitlines()]
        if option=="--quick-baseline":
            assert [(r["call"],r["args"].get("artifactId")) for r in calls]==[("artifact_create","probe-gismap"),("artifact_snapshot","probe-gismap"),("artifact_create","probe-gisterrain"),("artifact_snapshot","probe-gisterrain")]
        else:
            map_exports=[r for r in calls if r["call"]=="artifact_export" and r["args"]["artifactId"]=="probe-gismap"]
            assert len(map_exports)==4 and all(r["args"].get("format")=="map:out" for r in map_exports)
            for name in ("semantic_before","semantic_after_action","semantic_after_undo","semantic_after_redo"): assert summary["summary"]["gismap:"+name]["status"]=="passed"
            assert "gisterrain:redo" in summary["summary"]
    finally: shutil.rmtree(path.parent)

check("--quick-baseline"); check("--semantic-history")
print("quick baseline ordering and semantic export reuse: passed")
