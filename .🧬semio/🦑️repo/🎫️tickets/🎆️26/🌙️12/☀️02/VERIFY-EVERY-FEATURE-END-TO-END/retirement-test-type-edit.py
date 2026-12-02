from pathlib import Path
path=Path('🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🧪️tests/🟦️.ts')
text=path.read_text(encoding='utf-8')
old='String(BigInt(replacement[field])+1n):replacement[field]+1'
assert text.count(old)==1
path.write_text(text.replace(old,'String(BigInt(replacement[field])+1n):Number(replacement[field])+1'),encoding='utf-8',newline='')
