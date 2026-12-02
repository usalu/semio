from pathlib import Path
import json

root = Path('🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage')
def replace(path, changes):
    text = path.read_text(encoding='utf-8')
    for old, new, count in changes:
        assert text.count(old) == count, (path, old, text.count(old))
        text = text.replace(old, new)
    path.write_text(text, encoding='utf-8', newline='')

replace(root/'🧹️whole/🟦️.ts', [
    ('physical=lstatSync(image.image);', 'physical=lstatSync(image.image,{bigint:true});', 2),
    ('physical.nlink!==1)', 'physical.nlink!==1n)', 2),
    ('dev:physical.dev,ino:physical.ino,size:physical.size,allocatedBytes:nativeImageBackingAllocatedBytesV1(physical)', 'dev:String(physical.dev),ino:String(physical.ino),size:Number(physical.size),allocatedBytes:Number(nativeImageBackingAllocatedBytesV1(physical))', 2),
])
replace(root/'📤️publication/🌐️platform/🟦️.ts', [
    ('nativePhysicalIdentityTokenV1,nativePhysicalIdentityNumberV1,', 'nativePhysicalIdentityTokenV1,', 1),
    ('dev:nativePhysicalIdentityNumberV1(current.backing.dev),ino:nativePhysicalIdentityNumberV1(current.backing.ino)', 'dev:String(current.backing.dev),ino:String(current.backing.ino)', 1),
])
fixture = root/'🌐️platform/📋️contract/🧪️tests/🔣️.json'
data = json.loads(fixture.read_text(encoding='utf-8'))
for row in data['retirement']:
    image = row['value'].get('expectedImage', {})
    for field in ('dev', 'ino'):
        if field in image and isinstance(image[field], int): image[field] = str(image[field])
fixture.write_text(json.dumps(data, ensure_ascii=False, indent=2)+'\n', encoding='utf-8', newline='')
replace(root/'🌐️platform/📋️contract/🧪️tests/🟦️.ts', [
    ("key!='receiptSha256' AND (type!='integer' OR value<CASE WHEN key='size' THEN 1 ELSE 0 END OR value>9007199254740991)", "key IN ('size','allocatedBytes') AND (type!='integer' OR value<CASE WHEN key='size' THEN 1 ELSE 0 END OR value>9007199254740991)", 1),
    ("json_type(?1,'$.expectedImage.dev')='integer' AND json_type(?1,'$.expectedImage.ino')='integer'", "json_type(?1,'$.expectedImage.dev')='text' AND json_type(?1,'$.expectedImage.ino')='text' AND length(json_extract(?1,'$.expectedImage.dev')) BETWEEN 1 AND 20 AND length(json_extract(?1,'$.expectedImage.ino')) BETWEEN 1 AND 20 AND json_extract(?1,'$.expectedImage.dev') NOT GLOB '*[^0-9]*' AND json_extract(?1,'$.expectedImage.ino') NOT GLOB '*[^0-9]*' AND (json_extract(?1,'$.expectedImage.dev')='0' OR substr(json_extract(?1,'$.expectedImage.dev'),1,1)!='0') AND (json_extract(?1,'$.expectedImage.ino')='0' OR substr(json_extract(?1,'$.expectedImage.ino'),1,1)!='0')", 1),
    ('dev:1,ino:2,size:4096', 'dev:"1",ino:"2",size:4096', 1),
    ('dev:row.dev,ino:row.ino,size:row.size,allocatedBytes:row.blocks*512', 'dev:String(row.dev),ino:String(row.ino),size:row.size,allocatedBytes:row.blocks*512', 1),
    ('fs.lstatSync(image).ino).toBe(replacement.ino)', 'String(fs.lstatSync(image).ino)).toBe(replacement.ino)', 1),
    ('[field]:replacement[field]+1', '[field]:field==="dev"||field==="ino"?String(BigInt(replacement[field])+1n):replacement[field]+1', 1),
])
