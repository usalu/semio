"""🧭 WM1: the landing order of the closure of the given roots in the queue (`after` column united with stage.json `after`, transitively, topological with queue order). usage: order.py <queue.txt> <out.json> <root>..."""
import json,sys
L=[l.split() for l in open(sys.argv[1]) if l.strip()]
by={q[0]:q for q in L if len(q)>1};pos={q[0]:i for i,q in enumerate(L)}
def aft(i):
    q=by[i];a=[x for x in (q[2].split(",") if len(q)>2 else []) if x]
    try:a+=json.load(open(q[1]+"/stage.json")).get("after",[])
    except Exception:pass
    return [x for x in a if x in by]
c=set();todo=sys.argv[3:]
while todo:
    x=todo.pop()
    if x not in c:c.add(x);todo+=aft(x)
order=[];done=set()
def visit(x):
    if x in done:return
    done.add(x)
    for a in sorted(aft(x),key=lambda y:pos[y]):visit(a)
    order.append(x)
for x in sorted(c,key=lambda y:pos[y]):visit(x)
json.dump(order,open(sys.argv[2],"w"));print(order)
