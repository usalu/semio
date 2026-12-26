import os,difflib
T='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END'
F='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export/🧵️work/🦀️.rs'
os.chdir('/private/tmp/l2')
old=open(F,encoding='utf-8').read(); new=old
def once(a,b):
    global new
    assert new.count(a)==1,(a,new.count(a)); new=new.replace(a,b)
once('Self{Self{document_kind:Some(kind),..Self::default()}}','Self{let mut work=Self::default();work.document_kind=Some(kind);work}')
once('let data=self.data.as_mut().unwrap();let page=data.page.take().unwrap();let encoded=self.encoded();self.done=encoded&&data.pending.is_empty();self.phase=if self.done{7}else if encoded||data.pending.len()>=super::BASE64_INPUT_BYTES{4}else{3};',
     'let page=self.data.as_mut().unwrap().page.take().unwrap();let encoded=self.encoded();let pending=self.data.as_ref().unwrap().pending.len();self.done=encoded&&pending==0;self.phase=if self.done{7}else if encoded||pending>=super::BASE64_INPUT_BYTES{4}else{3};')
open(F,'w',encoding='utf-8').write(new)
open(T+'/raster-export-work-borrows-on-l2.patch','w',encoding='utf-8').write(''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),'a/'+F,'b/'+F)))
