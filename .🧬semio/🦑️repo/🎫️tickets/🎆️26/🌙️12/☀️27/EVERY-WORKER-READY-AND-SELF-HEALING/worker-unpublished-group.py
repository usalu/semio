"""Groups the own work of one machine (`saved` rows of a manifest) by folder and age for its owner. Arguments: destination folder, output Markdown file, origin."""
import sys,collections,time
rows=[l.split("\t") for l in open(sys.argv[1]+"/manifest.tsv",encoding="utf-8").read().split("\n")[1:] if l]
own=[r for r in rows if r[6].startswith("saved")];large=[r for r in rows if r[6]=="too-large" and r[5]!="live-same-size"];odd=[r for r in rows if r[6].startswith(("refused","secret"))]
day=lambda r:time.strftime("%d %b",time.localtime(int(r[3])/1000))
def folder(path):
    parts=path.split("/");return "/".join(parts[:7 if parts[0].startswith(".") else 4][:max(1,len(parts)-1)])
def table(title,rows,out):
    g=collections.defaultdict(list)
    for r in rows: g[folder(r[0])].append(r)
    out+=[f"## {title}: {len(rows)} files, {sum(int(r[2]) for r in rows)/1e6:.1f} MB","","| Folder | Files | MB | Oldest | Newest | Also on live |","|---|---|---|---|---|---|"]
    ordered=sorted(g.items(),key=lambda x:-len(x[1]))
    for f,x in ordered[:40]:
        x.sort(key=lambda r:int(r[3]));out.append(f"| `{f}` | {len(x)} | {sum(int(r[2]) for r in x)/1e6:.1f} | {day(x[0])} | {day(x[-1])} | {sum(r[5]=='live-other' for r in x)} |")
    if len(ordered)>40: out.append(f"| {len(ordered)-40} more folders | {sum(len(x) for _,x in ordered[40:])} | | | | |")
    out.append("")
out=[f"# 📦️ {sys.argv[3]}: files whose content exists nowhere else","",f"Written {time.strftime('%d %B, %H:%M')} from `manifest.tsv`. Nowhere else means: not on live at that path, not in the replica store, not in git on the hub. \"Also on live\" counts files live has with another content. Age is the file time on the machine.",""]
table("Saved on the hub",own,out);table("Above 1 MiB, NOT saved, not compared",large,out)
out+=[f"## Not read: {len(odd)} files",""]+[f"- `{r[0]}` ({r[2]} bytes): {r[6]}" for r in odd[:60]]
open(sys.argv[2],"w",encoding="utf-8").write("\n".join(out)+"\n");print("\n".join(out)[:7000])
