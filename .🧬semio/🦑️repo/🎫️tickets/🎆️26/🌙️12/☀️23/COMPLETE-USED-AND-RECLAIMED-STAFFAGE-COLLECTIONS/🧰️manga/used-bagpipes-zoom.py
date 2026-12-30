"""🔎️ Cuts one view out of a `look.ts` sheet and screenshots it large: used-bagpipes-zoom.py <look.html> <view index> <out.png> [width px]."""
import re,subprocess,sys,os,glob
html,index,out=sys.argv[1],int(sys.argv[2]),os.path.abspath(sys.argv[3])
width=int(sys.argv[4]) if len(sys.argv)>4 else 1800
svg=re.findall(r"<svg .*?</svg>",open(html,encoding="utf-8").read(),re.S)[index]
w,h=(float(v) for v in re.search(r'viewBox="[-\d.]+ [-\d.]+ ([\d.]+) ([\d.]+)"',svg).groups())
height=int(width*h/w)
svg=re.sub(r'<svg ([^>]*?)width="[^"]*" height="[^"]*"',rf'<svg \1width="{width}" height="{height}"',svg,count=1)
page=out[:-4]+".html"
open(page,"w",encoding="utf-8").write(f'<html><body style="margin:0;background:#fff">{svg}</body></html>')
chrome=next(p for p in ("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome","/Applications/Chromium.app/Contents/MacOS/Chromium",*glob.glob(os.path.expanduser("~/Library/Caches/ms-playwright/chromium-*/chrome-mac*/*.app/Contents/MacOS/*"))) if os.path.exists(p))
subprocess.run([chrome,"--headless=new","--disable-gpu","--hide-scrollbars","--force-device-scale-factor=1",f"--screenshot={out}",f"--window-size={width},{height}",f"file://{page}"],check=True,stderr=subprocess.DEVNULL)
os.remove(page)
print(out,width,height)
