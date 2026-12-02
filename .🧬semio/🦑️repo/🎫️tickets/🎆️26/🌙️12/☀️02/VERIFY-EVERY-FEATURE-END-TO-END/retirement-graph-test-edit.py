from pathlib import Path
path=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🟦️.ts')
text=path.read_text(encoding='utf-8')
old='physical=await lstat(backingPath),expectedImage={receiptSha256:new Bun.CryptoHasher("sha256").update(receiptBytes).digest("hex"),dev:physical.dev,ino:physical.ino,size:physical.size,allocatedBytes:nativeImageBackingAllocatedBytesV1(physical)}'
new='physical=await lstat(backingPath,{bigint:true}),expectedImage={receiptSha256:new Bun.CryptoHasher("sha256").update(receiptBytes).digest("hex"),dev:String(physical.dev),ino:String(physical.ino),size:Number(physical.size),allocatedBytes:Number(nativeImageBackingAllocatedBytesV1(physical))}'
assert text.count(old)==1
path.write_text(text.replace(old,new),encoding='utf-8',newline='')
