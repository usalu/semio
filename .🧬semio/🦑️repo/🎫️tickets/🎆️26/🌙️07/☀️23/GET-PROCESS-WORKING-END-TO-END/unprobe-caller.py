import re
p="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️testing/🎟️caller/🦀️.rs"
s=open(p).read()
s=re.sub(r'let mismatch_pre=format!\(.*?self\.fuel\);','',s,count=1,flags=re.S)
s=re.sub(r'if \(receipt\.retained_capacity_bytes,receipt\.released_bytes\)!=heap\{eprintln!\("\[MISMATCH\][^\n]*?\);\}(?=assert_eq!)','',s,count=1)
open(p,'w').write(s)
