import json
def N(i,k,p=None,tree=None):
    d={"id":i,"kind":k,"params":p or {}}
    if tree: d["tree"]=tree
    return d
def I(i,**p): return N(i,"input",p)
def O(i,**p): return N(i,"output",p)
def E(a,b,fp="",tp=""): return [a,b,fp,tp]
def T(nodes,edges):
    seeds={n["id"] for n in nodes if n["kind"]=="input"}
    return {"nodes":nodes,"edges":[[a,b,("out" if a in seeds else fp),tp] for a,b,fp,tp in edges]}
def F(i,tree,**p): return N(i,"cluster",p,tree)
def C(i,**p): return N(i,"call",p)
def src(i,**p): return I(i,**p)

add=T([I("a"),I("b"),N("s","math.add"),O("sum")],[E("a","s","a","a"),E("b","s","b","b"),E("s","sum","sum","v")])
double=T([I("x"),N("s","math.add"),O("y")],[E("x","s","x","a"),E("x","s","x","b"),E("s","y","sum","v")])
below=T([I("item"),I("limit"),N("t","math.less"),O("keep")],[E("item","t","item","a"),E("limit","t","limit","b"),E("t","keep","less","v")])
total=T([I("state"),I("item"),N("s","math.add"),O("state_out",channel="state")],[E("state","s","state","a"),E("item","s","item","b"),E("s","state_out","sum","v")])
count=T([I("n"),I("to"),N("s","math.add",{"b":1}),N("t","math.less"),O("n_out",channel="n"),O("again")],[E("n","s","n","a"),E("s","n_out","sum","v"),E("s","t","sum","a"),E("to","t","to","b"),E("t","again","less","v")])
boom=T([I("x"),N("f","test.fail"),O("y")],[E("x","f","x","a"),E("f","y","sum","v")])
whole=T([I("items",operators="list"),I("x"),O("y"),O("z")],[E("items","y","items","v"),E("x","z","x","v")])
two=T([I("x"),N("s","math.add",{"b":1}),N("t","math.add",{"b":10}),O("y"),O("z")],[E("x","s","x","a"),E("x","t","x","a"),E("s","y","sum","v"),E("t","z","sum","v")])
# triangular number by recursion: out = n + f(n-1) while 0 < n
rec=T([I("n"),N("lt","math.less",{"a":0}),N("dec","math.add",{"b":-1}),C("rec",function="f",otherwise=0),N("total","math.add"),O("out")],
      [E("n","lt","n","b"),E("n","dec","n","a"),E("lt","rec","less","when"),E("dec","rec","sum","n"),E("n","total","n","a"),E("rec","total","out","b"),E("total","out","sum","v")])
forever=T([I("n"),C("rec",function="g"),O("out")],[E("n","rec","n","n"),E("rec","out","out","v")])

cases=[]
def case(id,nodes,edges,expect=None,**more):
    c={"id":id,"nodes":nodes,"edges":edges,"expect":expect or {}}
    c.update(more); cases.append(c)

case("once-wired-and-literal",[src("p",v=2),F("f",add,b=5)],[E("p","f","v","a")],{"f":{"sum":7}})
case("once-definition-not-run",[F("f",add)],[],{"f":{}})
case("once-missing-input",[src("p",v=2),F("f",add)],[E("p","f","v","a")],{"f":{"error":"node `b` failed: missing input `b`","source":"b"}})
case("each-longest-repeats-last",[src("p",a=[1,2,3],b=[10,20]),F("f",add,mode="each")],[E("p","f","a","a"),E("p","f","b","b")],{"f":{"sum":[11,22,23]}})
case("each-scalar-is-constant",[src("p",a=[1,2],b=100),F("f",add,mode="each")],[E("p","f","a","a"),E("p","f","b","b")],{"f":{"sum":[101,102]}})
case("each-empty-list",[src("p",a=[],b=[1]),F("f",add,mode="each")],[E("p","f","a","a"),E("p","f","b","b")],{"f":{"sum":[]}})
case("each-without-lists",[F("f",add,mode="each",a=1,b=2)],[],{"f":{"sum":[3]}})
case("each-nested-lists",[src("p",x=[[1,2],3]),F("f",double,mode="each")],[E("p","f","x","x")],{"f":{"y":[[2,4],6]}})
case("each-declared-list-stays-whole",[src("p",items=[1,2],x=[5,6]),F("f",whole,mode="each")],[E("p","f","items","items"),E("p","f","x","x")],{"f":{"y":[[1,2],[1,2]],"z":[5,6]}})
case("each-two-outputs",[src("p",x=[1,2]),F("f",two,mode="each")],[E("p","f","x","x")],{"f":{"y":[2,3],"z":[11,12]}})
case("each-failing-item",[src("p",x=[1,2]),F("f",boom,mode="each")],[E("p","f","x","x")],{"f":{"error":"item 0: node `f` failed: invalid input: boom"}})
case("filter-splits",[src("p",items=[1,5,2,7]),F("f",below,mode="filter",limit=4)],[E("p","f","items","items")],{"f":{"kept":[1,2],"rejected":[5,7]}})
case("filter-empty",[F("f",below,mode="filter",limit=4,items=[])],[],{"f":{"kept":[],"rejected":[]}})
case("filter-items-not-a-list",[F("f",below,mode="filter",limit=4,items=3)],[],{"f":{"error":"`items` expects a list"}})
case("filter-keep-not-boolean",[F("f",T([I("item"),O("keep")],[E("item","keep","item","v")]),mode="filter",items=[1])],[],{"f":{"error":"item 0: `keep` expects a boolean"}})
case("fold-sums-and-records",[src("p",items=[1,2,3]),F("f",total,mode="fold",state=0)],[E("p","f","items","items")],{"f":{"state":6,"history":[1,3,6]}})
case("fold-empty-keeps-state",[F("f",total,mode="fold",state=9,items=[])],[],{"f":{"state":9,"history":[]}})
case("fold-missing-state",[F("f",total,mode="fold",items=[1])],[],{"f":{"error":"missing input `state`"}})
case("repeat-counts",[F("f",count,mode="repeat",n=0,to=5)],[],{"f":{"n":5}})
case("repeat-over-maximum",[F("f",count,mode="repeat",n=0,to=50,maximum=3)],[],{"f":{"error":"repeat did not finish within 3 rounds"}})
case("repeat-exactly-maximum",[F("f",count,mode="repeat",n=0,to=3,maximum=3)],[],{"f":{"n":3}})
case("repeat-bad-maximum",[F("f",count,mode="repeat",n=0,to=3,maximum=0)],[],{"f":{"error":"`maximum` expects a whole number from 1 to 1000000"}})
inner=T([I("x"),F("g",total,mode="fold",items=[1,2]),O("y")],[E("x","g","x","state"),E("g","y","state","v")])
case("each-of-fold",[src("p",x=[10,20]),F("f",inner,mode="each")],[E("p","f","x","x")],{"f":{"y":[13,23]}})
perrow=T([I("item"),I("index"),F("g",double),O("state_out",channel="state"),I("state"),N("s","math.add")],[E("item","g","item","x"),E("g","s","y","a"),E("state","s","state","b"),E("s","state_out","sum","v")])
case("fold-calls-nested-function",[F("f",perrow,mode="fold",state=0,items=[1,2])],[],{"f":{"state":6,"history":[2,6]}})
case("call-each",[F("d",double),src("p",x=[1,2]),C("c",function="d",mode="each")],[E("p","c","x","x")],{"d":{},"c":{"y":[2,4]}})
case("call-unknown-function",[C("c",function="nope")],[],{"c":{"error":"unknown function `nope`"}})
case("call-unknown-mode",[F("d",double),C("c",function="d",mode="sideways",x=1)],[],{"c":{"error":"unknown mode `sideways`"}})
case("recursion-ends",[F("f",rec),C("c",function="f",n=4)],[],{"c":{"out":10}})
case("recursion-hits-limit",[F("g",forever),C("c",function="g",n=1)],[],{"c":{"error":"node `rec` failed: recursion is deeper than 256","source":"rec"}})
guard=T([I("x"),N("f","test.fail"),O("y")],[E("x","f","x","a"),E("f","y","sum","v")])
case("when-false-never-runs-body",[F("f",guard,x=1,when=False,otherwise=7)],[],{"f":{"y":7}},forbidFail=True)
case("when-false-without-otherwise",[F("f",guard,x=1,when=False)],[],{"f":{}},forbidFail=True)
case("when-false-ignores-mode",[F("f",total,mode="fold",when=False,otherwise=0)],[],{"f":{"state":0,"history":0}})
case("when-true-runs",[F("f",add,a=1,b=2,when=True,otherwise=7)],[],{"f":{"sum":3}})
case("when-not-boolean",[F("f",add,a=1,b=2,when=3)],[],{"f":{"error":"`when` expects a boolean"}})
case("errors-stay-at-their-node",[src("p",x=1),N("a","test.fail"),N("b","math.add",{"b":1}),N("c","math.add",{"b":1}),N("d","math.add",{"b":1})],
     [E("p","a","x","a"),E("a","b","sum","a"),E("p","c","x","a"),E("b","d","sum","a")],
     {"a":{"error":"invalid input: boom"},"b":{"error":"node `a` failed: invalid input: boom","source":"a"},"c":{"sum":2},"d":{"error":"node `a` failed: invalid input: boom","source":"a"}})
case("missing-channel-blocks-only-reader",[src("p",x=1),N("b","math.add",{"b":1}),O("o")],[E("p","b","nope","a"),E("p","o","x","v")],
     {"b":{"error":"node `p` has no channel `nope`","source":"p"},"o":{"v":1}})
case("unused-failing-body-node",[F("f",T([I("x"),N("z","test.fail"),O("y")],[E("x","z","x","a"),E("x","y","x","v")]),x=4)],[],{"f":{"y":4}})
case("metadata-params-stay-out",[N("k","test.keys",{"a":1,"$extension":{"id":"x"}})],[],{"k":{"sum":1}})
case("refused-unknown-wire-end",[src("p",x=1)],[E("p","ghost","x","a")],refused="wire connects unknown node `ghost`")
case("refused-cycle",[N("a","math.add"),N("b","math.add")],[E("a","b","sum","a"),E("b","a","sum","a")],refused="cycle among nodes a, b")
case("waves-each",[src("p",x=[1,2,3]),F("f",T([I("x"),N("e","ext.double"),O("y")],[E("x","e","x","a"),E("e","y","sum","v")]),mode="each")],[E("p","f","x","x")],{"f":{"y":[2,4,6]}},waves=[3,0])
case("waves-fold",[F("f",T([I("state"),I("item"),N("e","ext.double"),N("s","math.add"),O("state_out",channel="state")],[E("item","e","item","a"),E("e","s","sum","a"),E("state","s","state","b"),E("s","state_out","sum","v")]),mode="fold",state=0,items=[1,2,3])],[],{"f":{"state":12,"history":[2,6,12]}},waves=[1,1,1,0])
json.dump({"cases":cases},open("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/⏱️evaluation/🧪️tests/🧩️functions/🧫️fixtures/🔣️.json","w"),ensure_ascii=False,indent=1)
print(len(cases))
