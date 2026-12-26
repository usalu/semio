import glob,base64,subprocess,sys,shutil
S='/private/tmp/claude-501/s/239517105492/scratchpad'
o='<body style="margin:0;background:#000;display:grid;grid-template-columns:repeat(3,1fr);gap:4px">'
for f in sorted(glob.glob(sys.argv[1]+'/*.jpg')): o+=f'<div style="color:#fff;font:14px sans-serif">{f[-10:]}<br><img style="width:100%" src="data:image/jpeg;base64,{base64.b64encode(open(f,"rb").read()).decode()}"></div>'
open(S+'/sheet.html','w').write(o)
subprocess.run(['/Applications/Google Chrome.app/Contents/MacOS/Google Chrome','--headless=new',f'--user-data-dir={S}/chr',f'--screenshot={S}/sheet.png','--window-size=1400,1000','--virtual-time-budget=2000',f'file://{S}/sheet.html'],timeout=40,stderr=subprocess.DEVNULL); shutil.rmtree(S+'/chr',ignore_errors=True)
