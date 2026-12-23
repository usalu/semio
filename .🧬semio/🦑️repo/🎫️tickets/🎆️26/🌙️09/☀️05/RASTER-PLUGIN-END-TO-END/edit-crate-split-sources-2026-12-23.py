import re,sys
x='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any'
commands=x+'/✏️editor/🎮️commands'
edits={}
def edit(path,old,new,count=1):
    text=edits.get(path) or open(path).read()
    assert text.count(old)==count or (count==0 and old in text),(path,old,text.count(old))
    edits[path]=text.replace(old,new)
def unmount(path,test):
    text=open(path).read()
    pattern=re.compile(r'(//#region 🧪️Tests\n)?#\[cfg\(test\)\]\n?#\[path ?= ?"'+re.escape(test)+r'"\]\n?mod tests;\n?(//#endregion 🧪️Tests\n?)?')
    result,found=pattern.subn('',text)
    assert found==1,(path,found)
    edits[path]=result.rstrip('\n')+'\n'
unmount(commands+'/🥞️flatten-layers/🧵️work/🦀️.rs','🧪️tests/🦀️.rs')
for node,test in [('🎬️set-active-example','🧪️tests/🔬️unit/🦀️.rs'),('📋️duplicate-layer','🧪️tests/🦀️.rs'),('📥️import-png','🧪️tests/🦀️.rs'),('🗂️arrange-layers','🧪️tests/🦀️.rs'),('🧹️delete-selection','🧪️tests/🦀️.rs'),('🩹️patch-layer','🧪️tests/🔬️unit/🦀️.rs'),('🚚️move-layer','🧪️tests/🦀️.rs')]:
    unmount(commands+'/'+node+'/🦀️.rs',test)
edit(commands+'/🪜️commands-2/🦀️.rs','\nfn stepped_brush_size(','\npub fn stepped_brush_size(')

owned=x+'/🧬️schema/🗺️owned-map/🦀️.rs'
assets=x+'/🧬️schema/🖼️asset-content-and-patch/🦀️.rs'
impl=next(line for line in open(assets).read().split('\n') if line.startswith('impl<V:semio_framework_dsl_record::BorrowedDslField>') and 'for RasterOwnedMap<V>' in line)
edit(assets,impl+'\n','')
edit(assets,'#[path="map-receiving.rs"]\nmod map_receiving;\n\n','')
edit(owned,'pub(super) ','',0)
edit(owned,'pub(crate) fn append_','pub fn append_',2)
edit(owned,'backed owned map behind the raster assets and adjustment parameters.\n','backed owned map behind the raster assets and adjustment parameters.\n\n#[path = "../🖼️asset-content-and-patch/map-receiving.rs"]\nmod map_receiving;\n')
edits[owned]=edits[owned].rstrip('\n')+'\n\n'+impl+'\n'
edit(x+'/🧬️schema/🦀️.rs','#[path = "🗺️owned-map/🦀️.rs"]\nmod owned_map;\npub use owned_map::*;','pub use semio_s_artifact_raster_raster_owned_map::*;')
edit(x+'/🧬️schema/📦️packages/🦀️rust/Cargo.toml','semio-s-artifact-raster-raster-selection = { workspace = true }\n','semio-s-artifact-raster-raster-owned-map = { workspace = true }\nsemio-s-artifact-raster-raster-selection = { workspace = true }\n')

tests=x+'/🧪️tests/🥣️companion/🦀️.rs'
for name,path in [('io_binary_snapshot_tests','💾️binary/📸️snapshot/🧪️tests/🔬️unit'),('io_sqlite_snapshot_tests','🪶️sqlite/📸️snapshot/🧪️tests'),('binary_tests','💾️binary/🧬️mutations/🧪️tests/🔬️unit'),('io_text_snapshot_tests','📝️text/📸️snapshot/🧪️tests/🔬️unit')]:
    edit(tests,f'#[path = "../../🚪️io/{path}/🦀️.rs"]\nmod {name};\n','')
for path,text in edits.items():
    open(path,'w').write(text)
    print(path)
