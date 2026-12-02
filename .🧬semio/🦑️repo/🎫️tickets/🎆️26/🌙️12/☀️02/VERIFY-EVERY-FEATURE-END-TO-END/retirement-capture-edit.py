from pathlib import Path
path=Path('🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/🟦️.ts')
text=path.read_text(encoding='utf-8')
for digest in ('hash(receipt.bytes)', 'intent.receiptSha256'):
    old='Object.freeze({receiptSha256:'+digest+',dev:String(physical.dev),ino:String(physical.ino),size:Number(physical.size),allocatedBytes:Number(nativeImageBackingAllocatedBytesV1(physical))})'
    assert text.count(old)==1
    text=text.replace(old,'nativeImageRetirementExpectationV1('+digest+',physical)')
path.write_text(text,encoding='utf-8',newline='')
