"""🔀️ Lays live's or the stage's program text of the two waiting-small stages into the copy turn-9; the mended tests stay. usage, from the checkout root: python3 -I outside/program-text.py live|stage"""
import json,os,shutil,sys
H=os.path.expanduser("~/.local/share/semio/");J=H+"wait-outside-joint-CHECK-ONLY-stage";M=H+"bounded-mirrors/turn-9/";n=0
for p,b in json.load(open(J+"/stage.json"))["bases"].items():
    test="🧪️tests" in p
    if sys.argv[1]=="stage" or test:shutil.copyfile(J+"/tree/"+p,M+p)
    elif b:shutil.copyfile(p,M+p);n+=1
print(sys.argv[1],"program text;",n,"files from live")
