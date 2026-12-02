from pathlib import Path
base=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library')
files=['⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/⚡️recovery/🧪️tests/🟦️.ts','🏗️build/📸️snapshot/🧊️frozen/🧪️tests/🟦️.ts','🏗️build/📸️snapshot/⏩️advance/🟦️.ts','🏗️build/📸️snapshot/🧪️tests/🟦️.ts','🏗️build/📸️snapshot/🟦️.ts']
for name in files:
 p=base/name;s=p.read_text();p.write_text(s.replace('🚉️land/🔬️gates/🟦️.ts','🚉️land/🪟️overlay/🟦️.ts'))
