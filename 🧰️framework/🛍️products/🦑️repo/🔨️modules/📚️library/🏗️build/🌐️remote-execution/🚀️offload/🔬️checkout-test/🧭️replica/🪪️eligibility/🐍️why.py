import json,sys
rules=json.load(open(sys.argv[1]))["why"]
def render(language,rows):
    words=rules[language]
    if not rows:return ""
    parts=[]
    for row in rows[:rules["maximumRows"]]:
        if row["liveness"] is None:head=words["no-record"].replace("{origin}",row["origin"])
        elif row.get("withheld"):head=words["withholds"].replace("{origin}",row["origin"]).replace("{liveness}",row["liveness"]).replace("{withheld}",", ".join(row["withheld"]))
        else:
            template=words["staged"] if row["stage"] is not None and row["stageCount"]>0 else words["plain"]
            head=template.replace("{origin}",row["origin"]).replace("{liveness}",row["liveness"]).replace("{stage}",str(row["stage"])).replace("{index}",str(row["stageIndex"])).replace("{count}",str(row["stageCount"]))
        fault,key=(row["fault"],"fault") if row["fault"] else (row["lastFault"],"last-fault")
        if fault:head+=words[key].replace("{fault}",fault[:rules["maximumFaultCharacters"]])
        parts.append(head)
    rest=len(rows)-rules["maximumRows"]
    if rest>0:parts.append(words["more"].replace("{count}",str(rest)))
    return rules["prefix"]+rules["separator"].join(parts)
cases=json.load(sys.stdin)
print(json.dumps([{"en":render("en",case),"de":render("de",case)} for case in cases],ensure_ascii=False))
