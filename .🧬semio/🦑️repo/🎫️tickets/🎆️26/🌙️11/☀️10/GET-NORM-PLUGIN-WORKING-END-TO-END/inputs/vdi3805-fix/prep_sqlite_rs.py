import re
D="stage/tree/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/"
def rd(f): return open(D+f,encoding="utf-8").read()
def wr(f,s): open(D+f,"w",encoding="utf-8").write(s)
def cut(s,old,new="",n=1):
    assert s.count(old)==n,(old[:70],s.count(old)); return s.replace(old,new)
s=rd("🦀️.rs")
s=cut(s,"CatalogIndex, CatalogIndexEntry, ","")
s=cut(s,"for x in &snapshot.index.entries{bound_texts(&mut bound,&[&x.product_id])?;for value in &x.tags{bound_texts(&mut bound,&[value])?;}}","")
a=s.index(" for(position,x)in snapshot.index.entries.iter().enumerate()"); b=s.index("\n",a)
assert 'strings(out,"vdi3805_index_tag",parent,&x.tags)?;}' in s[a:b]; s=s[:a]+s[b+1:]
s=cut(s,'let index_entries=entities(database,"vdi3805_index_entry",6,&[],control)?;let tags=entities(database,"vdi3805_index_tag",4,&[],control)?;',"")
s=cut(s,"let ig=groups(&index_entries,&documents,true,control)?;let tagg=groups(&tags,&index_entries,true,control)?;","")
s=cut(s,"index:CatalogIndex{entries:Vec::new()},","")
a=s.index(" for x in siblings(&ig,1){"); b=s.index("\n",a); s=s[:a]+s[b+1:]
s=cut(s,"self.index.entries.len(),","")
a=s.index("for(index,entry)in self.index.entries.iter().enumerate()"); b=s.index("for(index,geometry)in self.geometry.values()",a); s=s[:a]+s[b:]
wr("🦀️.rs",s)
print([l[:80] for l in s.split("\n") if "ndex_" in l or "index.entries" in l or "ig," in l])
ad=rd("🛂️admission/🦀️.rs")
a=ad.index("  for(index,x)in n::list(n::field(n::record(n::field(root,4)?)?,0)?)?"); b=ad.index("\n",a); ad=ad[:a]+ad[b+1:] if False else ad[:a]+ad[b+1:]
ad=cut(ad," for entry in n::list(n::field(n::record(n::field(root,4)?)?,0)?)?{let e=n::record(entry)?;rows=n::add(rows,n::add(1,n::list(n::field(e,2)?)?.len())?)?;}","") if " for entry in n::list(n::field(n::record(n::field(root,4)?)?,0)?)?{" in ad else ad
print([ (i+1,l[:90]) for i,l in enumerate(ad.split("\n")) if "root,4" in l or "root,5" in l or "root,6" in l or "root,7" in l or "[1,5,6]" in l])
wr("🛂️admission/🦀️.rs",ad)
