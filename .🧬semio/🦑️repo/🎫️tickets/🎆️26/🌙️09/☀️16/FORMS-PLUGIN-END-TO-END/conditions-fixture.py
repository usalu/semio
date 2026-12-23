"""Writes the shared condition-rule vectors; run from the visibility folder."""
import json
var=lambda n:{"kind":"var","name":n}
const=lambda v:{"kind":"const","value":v}
def bin_(k,n,v): return {"kind":k,"left":var(n),"right":const(v)}
eq=lambda n,v:bin_("eq",n,v); gt=lambda n,v:bin_("greater",n,v); lt=lambda n,v:bin_("less",n,v); has=lambda n,v:bin_("contains",n,v)
no=lambda e:{"kind":"not","expr":e}
all_=lambda *i:{"kind":"and","items":list(i)}; any_=lambda *i:{"kind":"or","items":list(i)}
empty=lambda n:any_(eq(n,None),eq(n,""),eq(n,[])); answered=lambda n:no(empty(n))
opt=lambda *p:[{"value":v,"label":l} for v,l in p]
def q(i,kind,label,**extra): return {"id":i,"kind":kind,"label":label,**extra}
steps=[{"id":"p1","title":"One","blocks":[
 q("name","text","Name"),q("age","number","Age",min=18),q("colors","multi","Colours",options=opt(("red","Red"),("blue","Blue"))),
 q("pet","single","Pet",options=opt(("cat","Cat"),("dog","Dog"))),q("news","boolean","News"),q("born","date","Born"),q("intro","note","Intro",text="Hello")]},
 {"id":"p2","title":"Two","blocks":[q("why","text","Why"),q("later","text","Later")]}]
why={"question":"why"}; page={"step":"p2"}; first={"question":"name"}
edits=[]
def edit(name,before,path,action,value,after=None,error=None,target=why):
    case={"name":name,"target":target,"before":before,"path":path,"action":action,"value":value}
    case.update({"error":error} if error else {"after":after}); edits.append(case)
edit("first rule reads the nearest earlier question",None,"","add","",answered("born"))
edit("a page rule reads the earlier pages only",None,"","add","",answered("born"),target=page)
edit("the first question has nothing to read",None,"","add","",error="no-earlier-question",target=first)
edit("second rule wraps into all",answered("born"),"","add","",all_(answered("born"),answered("born")))
edit("add inside a group",any_(eq("pet","cat"),answered("name")),"","add","",any_(eq("pet","cat"),answered("name"),answered("born")))
edit("nested group takes the other mode",all_(eq("pet","cat"),eq("news",True)),"","addGroup","",all_(eq("pet","cat"),eq("news",True),any_(answered("born"))))
edit("add in a nested group",all_(eq("pet","cat"),any_(eq("news",True))),"1","add","",all_(eq("pet","cat"),any_(eq("news",True),answered("born"))))
edit("match any",all_(eq("pet","cat"),eq("news",True)),"","mode","any",any_(eq("pet","cat"),eq("news",True)))
edit("remove a rule",all_(eq("pet","cat"),eq("news",True)),"0","remove","",all_(eq("news",True)))
edit("removing the last rule of a group removes the group",all_(eq("pet","cat"),any_(eq("news",True))),"1/0","remove","",all_(eq("pet","cat")))
edit("removing the only rule always shows",eq("pet","cat"),"","remove","",None)
edit("clear",all_(eq("pet","cat"),eq("news",True)),"","clear","",None)
edit("choose a choice question",answered("born"),"","question","pet",answered("pet"))
edit("keeping the comparison across questions",eq("name","x"),"","question","pet",eq("pet","cat"))
edit("a later question is refused",answered("born"),"","question","later",error="unknown-question")
edit("is on a single choice",answered("pet"),"","operator","is",eq("pet","cat"))
edit("is not",eq("pet","dog"),"","operator","isNot",no(eq("pet","dog")))
edit("does not contain",has("colors","blue"),"","operator","notContains",no(has("colors","blue")))
edit("is empty",eq("pet","cat"),"","operator","empty",empty("pet"))
edit("number starts at the minimum",answered("age"),"","operator","greater",gt("age",18))
edit("date is before",answered("born"),"","operator","before",lt("born","2000-01-01"))
edit("an operator of another kind is refused",answered("pet"),"","operator","greater",error="invalid-value")
edit("choose a choice",eq("pet","cat"),"","value","dog",eq("pet","dog"))
edit("number from text",gt("age",18),"","value","21",gt("age",21))
edit("decimal number",lt("age",18),"","value",2.5,lt("age",2.5))
edit("yes or no",eq("news",True),"","value","false",eq("news",False))
edit("date value",lt("born","2000-01-01"),"","value","1990-05-17",lt("born","1990-05-17"))
edit("text value",has("name",""),"","value","Ada",has("name","Ada"))
edit("unknown choice is refused",eq("pet","cat"),"","value","fish",error="invalid-value")
edit("wrong number is refused",gt("age",18),"","value","many",error="invalid-value")
edit("stale path is refused",all_(eq("pet","cat")),"9","remove","",error="invalid-path")
edit("malformed path is refused",eq("pet","cat"),"a","remove","",error="invalid-path")
edit("unknown action is refused",eq("pet","cat"),"","rename","",error="invalid-condition-edit")
edit("page rule value",eq("pet","cat"),"","value","dog",eq("pet","dog"),target=page)
edit("repair a deleted question",all_(eq("gone","x"),eq("pet","cat")),"0","repair","",all_(eq("pet","cat")))
edit("repair a later question",eq("later","x"),"","repair","",None)
edit("repair a removed choice",eq("pet","fish"),"","repair","",eq("pet","cat"))
edit("repair a changed question",gt("pet",3),"","repair","",eq("pet","cat"))
edit("repair a wrong value",eq("age","old"),"","repair","",eq("age",18))
edit("repair leaves a sound rule",eq("pet","cat"),"","repair","",eq("pet","cat"))
edit("repair removes what cannot be shown",all_(const(True),eq("pet","cat")),"0","repair","",all_(eq("pet","cat")))
issues=[]
def issue(name,condition,found,target=why): issues.append({"name":name,"target":target,"condition":condition,"issues":[{"path":p,"code":c,"question":i} for p,c,i in found]})
issue("sound rules",all_(eq("pet","cat"),any_(gt("age",20),answered("name"),eq("news",True))),[])
issue("deleted question",eq("gone","x"),[("","missing-question","gone")])
issue("own answer",answered("why"),[("","later-question","why")])
issue("later question in a group",any_(eq("pet","cat"),answered("later")),[("1","later-question","later")])
issue("same page is not earlier for a page",answered("why"),[("","later-question","why")],target=page)
issue("removed choice",all_(any_(eq("pet","fish"))),[("0/0","missing-option","pet")])
issue("removed choice of a multiple choice",no(has("colors","green")),[("","missing-option","colors")])
issue("changed kind",gt("name",3),[("","operator-mismatch","name")])
issue("changed value kind",eq("news","yes"),[("","value-mismatch","news")])
issue("a note has no answer",answered("intro"),[("","operator-mismatch","intro")])
issue("an expression the editor cannot show",all_(const(True)),[("0","unsupported","")])
sentences=[]
def say(condition,en,de): sentences.append({"condition":condition,"en":en,"de":de})
say(None,"Always shown.","Wird immer angezeigt.")
say(eq("pet","cat"),"Shown when “Pet” is “Cat”.","Angezeigt, wenn „Pet“ ist „Cat“.")
say(no(eq("news",True)),"Shown when “News” is not Yes.","Angezeigt, wenn „News“ ist nicht Ja.")
say(answered("name"),"Shown when “Name” is answered.","Angezeigt, wenn „Name“ ist beantwortet.")
say(empty("name"),"Shown when “Name” is empty.","Angezeigt, wenn „Name“ ist leer.")
say(gt("age",20),"Shown when “Age” is greater than 20.","Angezeigt, wenn „Age“ ist größer als 20.")
say(lt("age",2.5),"Shown when “Age” is less than 2.5.","Angezeigt, wenn „Age“ ist kleiner als 2.5.")
say(has("colors","red"),"Shown when “Colours” contains “Red”.","Angezeigt, wenn „Colours“ enthält „Red“.")
say(no(has("name","x")),"Shown when “Name” does not contain “x”.","Angezeigt, wenn „Name“ enthält nicht „x“.")
say(lt("born","2000-01-01"),"Shown when “Born” is before 2000-01-01.","Angezeigt, wenn „Born“ ist vor 2000-01-01.")
say(gt("born","2000-01-01"),"Shown when “Born” is after 2000-01-01.","Angezeigt, wenn „Born“ ist nach 2000-01-01.")
say(all_(eq("pet","dog"),any_(eq("news",True),gt("age",20))),"Shown when “Pet” is “Dog” and (“News” is Yes or “Age” is greater than 20).","Angezeigt, wenn „Pet“ ist „Dog“ und („News“ ist Ja oder „Age“ ist größer als 20).")
say(eq("gone","x"),"Shown when a deleted question is “x”.","Angezeigt, wenn eine gelöschte Frage ist „x“.")
say(const(True),"Shown when a rule that cannot be shown holds.","Angezeigt, wenn eine nicht darstellbare Regel gilt.")
semantics=[]
def means(expr,answers,shown): semantics.append({"expr":expr,"answers":answers,"shown":shown})
for blank in [{}, {"name":""}, {"name":None}, {"name":[]}]:
    means(empty("name"),blank,True); means(answered("name"),blank,False)
means(answered("name"),{"name":"Ada"},True); means(answered("age"),{"age":0},True); means(answered("news"),{"news":False},True)
means(no(eq("pet","cat")),{},True); means(no(eq("pet","cat")),{"pet":"cat"},False)
means(no(has("colors","red")),{"colors":["blue"]},True); means(has("colors","red"),{"colors":["red","blue"]},True)
means(gt("age",20),{"age":21},True); means(gt("age",20),{},False); means(lt("born","2000-01-01"),{"born":"1999-12-31"},True)
renames=[{"name":"a renamed choice is followed everywhere","question":"pet","old":"cat","new":"lion",
 "conditions":{"why":all_(eq("pet","cat"),no(eq("pet","dog"))),"later":any_(no(eq("pet","cat")),eq("name","cat")),"p2":eq("pet","cat"),"news":eq("name","cat")},
 "changed":{"why":all_(eq("pet","lion"),no(eq("pet","dog"))),"later":any_(no(eq("pet","lion")),eq("name","cat")),"p2":eq("pet","lion")}},
 {"name":"a renamed choice of a multiple choice","question":"colors","old":"red","new":"crimson","conditions":{"why":no(has("colors","red"))},"changed":{"why":no(has("colors","crimson"))}}]
json.dump({"steps":steps,"edits":edits,"issues":issues,"sentences":sentences,"semantics":semantics,"renames":renames},open("🧪️tests/🧫️fixtures/🔣️.json","w",encoding="utf-8"),ensure_ascii=False,indent=1)
