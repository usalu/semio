import sys
root=sys.argv[1]
def sub(p,o,n):
    s=open(root+p).read(); assert s.count(o)==1,(p,o,s.count(o)); open(root+p,"w").write(s.replace(o,n))
M="🧰️framework/🛍️products/💻️os/🔨️modules/"
p=M+"🏪️store/🚪️io/📝️text/📦️document-spr-pack-and-history-composition/🦀️.rs"
s=open(root+p).read()
genesis=[l for l in s.split("\n") if l.startswith("    let initial_snapshot = producer.decode_genesis_pack(pack)")]
assert len(genesis)==1
line=genesis[0]+"\n"
assert s.count(line)==1
s=s.replace(line,"")
anchor="    let edits = ArtifactHistoryLedger::try_from_preflighted(edits).map_err(|_| TextError::new(semio_framework_value::ValueRefusalKind::OwnershipLimit, \"history edit capacity exceeded\""
assert s.count(anchor)==1
s=s.replace(anchor,line+anchor); open(root+p,"w").write(s)
sub(M+"📡️spr/📜️history/🧬️schema/🦀️.rs",
    "let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: retirement.next_capacity_byte_demand(4096).map_err(quote)?,",
    "let body = retirement.next_copy_byte_demand().map_err(quote)?.max(4096);\n                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: body, maximum_capacity_bytes: retirement.next_capacity_byte_demand(body).map_err(quote)?,")
