"""Compares the rows of lost-lines-since-1219.tsv for g1-m10 since 27 December 04:00 with the reference list; prints each row of both."""
import csv,os,sys,json,time
here=os.path.dirname(os.path.abspath(__file__))
since=time.mktime((2026,12,27,4,0,0,0,0,-1))*1000
def read(name):
    with open(os.path.join(here,name),encoding="utf8") as handle:return list(csv.DictReader(handle,delimiter="\t",quoting=csv.QUOTE_NONE))
ours={(r["path"],r["overwriting_hlc"]):r for r in read("lost-lines-since-1219.tsv") if r["overwriting_origin"]=="g1-m10" and int(r["overwriting_hlc"].split("-")[0])>=since}
theirs={(r["path"],r["m10_hlc"]):r for r in read("overwritten-by-g1-m10-2026-12-27.tsv")}
for key,row in theirs.items():
    mine=ours.get(key)
    print(key[0][-70:],"ref",row["overwritten_origin"],row["their_added_lines"],row["their_lines_missing_live"],"|","audit "+" ".join([mine["losing_origin"],mine["kind"],mine["merge"],mine["dropped"],mine["still_missing"],"same-prior" if mine["losing_hlc"]==row["overwritten_hlc"] else "OTHER-PRIOR "+mine["losing_hlc"]]) if mine else "audit: no row")
for key in ours.keys()-theirs.keys():
    mine=ours[key];print("ONLY AUDIT",key[0][-90:],mine["losing_origin"],mine["kind"],mine["dropped"],mine["still_missing"],mine["overwriting_time"])
