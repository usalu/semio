from pathlib import Path
root=Path(__file__).resolve().parents[7]
p=root/"🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encode/🦀️.rs"
s=p.read_text(); start=s.index("impl<T:DslField> FieldProjectionSource for T{"); end=s.index("\n}",start); block=s[start:end]
for expression in ("T::projection_work_bound(path)","T::projection_key_work_bound(path,index)","DslField::projection_key_view(self,path,index)"):
 assert "".join(expression.split()) in "".join(block.split()), expression
start=s.index("impl<T:crate::BorrowedDslVariants> FieldProjectionSource"); block=s[start:]
for expression in ("T::projected_borrowed_variant_work_bound(path)","T::projected_borrowed_variant_key_work_bound(path,index)","self.source.projected_borrowed_variant_key_view(path,index)"):
 assert "".join(expression.split()) in "".join(block.split()), expression
assert 'nonzero field projection Work requires its authored funded port' in s
assert 'nonzero key projection Work requires its authored funded port' in s
print("Projection bounds and borrowed key views forward while nonzero unfunded work refuses")
