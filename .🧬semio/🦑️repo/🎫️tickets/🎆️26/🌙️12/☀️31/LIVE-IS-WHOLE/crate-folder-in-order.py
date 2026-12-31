"""🩹 Runs crate-folder.py of change-sets with `mounted` filled before the loop that reads it, as long as their file has it the wrong way round (seen 31 December, 05:56:56); otherwise runs it as it is. Changes no file. Same arguments."""
import glob,os,sys
F=glob.glob(os.path.dirname(os.path.abspath(__file__))+"/../../☀️27/LOGICAL*/crate-folder.py")[0];t=open(F,encoding="utf8").read();a="while stack:\n    p=stack.pop()\n";b="mounted={}\nfor d in seen:\n    for kind,q in w.roots(d+\"/Cargo.toml\"):\n        for x in w.crate(d+\"/Cargo.toml\",kind,q)[\"files\"]:mounted[x]=d\n"
if t.count(a)==1 and t.count(b)==1 and t.index(a)<t.index(b):t=t.replace(b,"\n",1).replace(a,b+a,1)
__file__=os.path.abspath(F);sys.argv[0]=__file__;exec(compile(t,__file__,"exec"),{"__file__":__file__,"__name__":"__main__"})
