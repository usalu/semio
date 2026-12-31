#!/usr/bin/python3 -I
"""🎭 An invented MCP server for the trial of the light front, in the place of the native `semio-os-mcp` (SEMIO_OS_MCP_BIN): answers initialize, tools/list, ping and three harmless tools line by line, one of them slowly and cancellable, and ends with its input. Holds nothing, writes nothing."""
import json,queue,sys,threading,time
out=threading.Lock();gone=set()
def say(m):
    with out:sys.stdout.write(json.dumps(m)+"\n");sys.stdout.flush()
tools=[{"name":n,"description":d,"inputSchema":{"type":"object","properties":{}},"annotations":{"readOnlyHint":True}} for n,d in(("stand_in_echo","answers a fixed text"),("stand_in_large","answers 200 KB"),("stand_in_slow","answers after 5 s unless cancelled"))]
def call(i,name):
    if name=="stand_in_slow":
        for _ in range(50):
            time.sleep(.1)
            if i in gone:return
    text={"stand_in_echo":"echo","stand_in_large":"x"*200000,"stand_in_slow":"slow"}.get(name)
    say({"jsonrpc":"2.0","id":i,"result":{"content":[{"type":"text","text":text}]}} if text else {"jsonrpc":"2.0","id":i,"error":{"code":-32602,"message":"unknown tool"}})
if sys.argv[1:]==["--version"]:print("semio-os-mcp stand-in 0");sys.exit()
for line in sys.stdin:
    try:m=json.loads(line)
    except ValueError:continue
    k,i=m.get("method"),m.get("id")
    if k=="initialize":say({"jsonrpc":"2.0","id":i,"result":{"protocolVersion":m["params"].get("protocolVersion","2025-06-18"),"capabilities":{"tools":{}},"serverInfo":{"name":"stand-in","version":"0"}}})
    elif k=="tools/list":say({"jsonrpc":"2.0","id":i,"result":{"tools":tools}})
    elif k=="ping":say({"jsonrpc":"2.0","id":i,"result":{}})
    elif k=="tools/call":threading.Thread(target=call,args=(i,m["params"]["name"]),daemon=True).start()
    elif k=="notifications/cancelled":gone.add(m["params"]["requestId"])
    elif i is not None:say({"jsonrpc":"2.0","id":i,"error":{"code":-32601,"message":"unknown method"}})
