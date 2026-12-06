import sys
L=[l.split() for l in open("../H403/queue.txt").read().splitlines() if l.strip()]
by={q[0]:q for q in L}
want=set();todo=sys.argv[2:]
while todo:
    x=todo.pop()
    if x in want or x not in by:continue
    want.add(x);todo+=[a for a in (by[x][2].split(",") if len(by[x])>2 else []) if a]
out=[" ".join(q) for q in L if q[0] in want]
open(sys.argv[1],"w").write("\n".join(out)+"\n");print(len(out),"lines")
