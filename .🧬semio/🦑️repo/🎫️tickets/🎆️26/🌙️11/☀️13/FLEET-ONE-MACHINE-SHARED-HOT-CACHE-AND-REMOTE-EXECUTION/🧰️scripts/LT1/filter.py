import sys,re
T=sys.argv[1]; out=sys.argv[2]
files=set(l[len("/Users/ueli/Documents/semio/"):] for l in open(T+"/🗑️generated/LT1/files.txt").read().split("\n"))
n=0
for l in open(out):
    m=re.match(r"(.*?)\((\d+),(\d+)\): error",l)
    if m and m.group(1) in files:
        n+=1; print(n, l.replace("🧰️framework/","").replace("🛍️products/🦑️repo/🔨️modules/📚️library/","")[:int(sys.argv[3]) if len(sys.argv)>3 else 230].rstrip())
print(n,"errors in the 31 files")
