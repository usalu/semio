import sys,re
P=sys.argv[1]+"/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
def rd(p): return open(P+p).read()
def wr(p,s): open(P+p,'w').write(s)
def sub(p,a,b,n=1):
    s=rd(p); assert s.count(a)==n,(p[-70:],a[:90],s.count(a)); wr(p,s.replace(a,b))
def cut(p,start,end,new):
    s=rd(p); i=s.index(start); j=s.index(end,i)+len(end); assert s.count(start)>=1; wr(p,s[:i]+new+s[j:])
E="🧵️instance/📨️dispatch/📥️staging/📤️emit/🎟️original/🦀️.rs"
M="🧵️retained-command/🔄️full-operation/📥️emission/🦀️.rs"
R="🧵️instance/📨️dispatch/📥️staging/🎟️producers/🦀️.rs"
sub(E,"artifact_generation:self.stores.store.generation_now(),config_generation","artifact_generation:operation.generation.0,config_generation") if False else None
sub(E,"    let frontier=OriginalEmissionPublicationFrontier{canonical_revision:self.stores.store.content_revision_now(),artifact_generation:self.stores.store.generation_now(),",
      "    let operation=source.operation.unwrap();\n    let frontier=OriginalEmissionPublicationFrontier{canonical_revision:self.stores.store.content_revision_now(),artifact_generation:operation.generation.0,")
cut(E,"    let operation=source.operation.unwrap();if operation.generation.0!=frontier",'return Err(invalid("original emission Store frontier changed before its mounted birth").into())}\n',"")
sub(E,"if mounted.canonical_revision!=self.stores.store.content_revision_now()||mounted.artifact_generation!=self.stores.store.generation_now()||mounted.config_generation!=self.stores.config_store.generation_now()||mounted.draft_generation!=self.stores.draft_store.generation_now()||mounted.captured_child_content_generation!=self.child_composition.child_content_generation||!self.tools",
      "if !self.tools")
sub(E,"original emission publication destination or captured Store frontier changed","original emission publication destination changed")
sub(E," let id=operation.operation.0;\n    if !self.tools"," let id=operation.operation.0;\n    if !self.tools") if False else None
s=rd(E)
s=s.replace("let mounted=source.mounted.as_ref().unwrap();let operation=source.operation.unwrap();","let operation=source.operation.unwrap();"); wr(E,s)
# reserved mount
s=rd(R)
a="artifact_generation:self.stores.store.generation_now(),config_generation"
assert s.count(a)==1
s=s.replace("let frontier=OriginalEmissionPublicationFrontier{canonical_revision","let operation=self.media.pending_reserved_producer_permit.as_ref().ok_or_else(||ValueError::invariant(\"reserved mount lost its producer permit\"))?.0.operation;let frontier=OriginalEmissionPublicationFrontier{canonical_revision")
s=s.replace(a,"artifact_generation:operation.generation.0,config_generation")
b='let operation=self.media.pending_reserved_producer_permit.as_ref().ok_or_else(||ValueError::invariant("reserved mount lost its producer permit"))?.0.operation;let prepared'
assert s.count(b)==1; s=s.replace(b,'let prepared')
c="if mounted.canonical_revision!=self.stores.store.content_revision_now()||mounted.artifact_generation!=self.stores.store.generation_now()||mounted.config_generation!=self.stores.config_store.generation_now()||mounted.draft_generation!=self.stores.draft_store.generation_now()||mounted.captured_child_content_generation!=self.child_composition.child_content_generation||!self.tools"
assert s.count(c)==1; s=s.replace(c,"if !self.tools")
s=s.replace("let mounted=owner.mounted.as_ref().unwrap();let operation=owner.operation","let operation=owner.operation")
wr(R,s)
s=rd(M)
i=s.index("  if authority.operation.generation.0!=frontier.artifact_generation"); j=s.index("\n",i)+1
wr(M,s[:i]+s[j:])
# publication: a tool or utility selection reads no document
T="🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs"
sub(T,"|| A::command_ignores_document(&mounted.verb))","|| A::command_ignores_document(&mounted.verb) || matches!(mounted.verb.as_str(), semio_framework::SET_ACTIVE_TOOL_ACTION_ID | semio_framework::SET_ACTIVE_UTILITY_ACTION_ID))")
# window captures keep the snapshot of their own turn
for f in ["🪟️window/🎚️config/🎟️capture/🦀️.rs","🪟️window/🫧️transient/🎟️capture/🦀️.rs"]:
    s=rd(f); i=s.index("let current=owner."); k=s.rindex("\n",0,i)+1; j=s.index('partition frontier changed").into())}',i)+len('partition frontier changed").into())}')
    line_start=s[k:i]
    wr(f,s[:k]+line_start+s[j:])
# export preparation overtaken by a document edit is refused, never fatal
D="🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs"
sub(D,'return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"media preparation requires its exact captured canonical revision and generation").into())',
      'return Err(MediaError::Payload(port.to_owned(),"the document changed while this export was prepared".into()).into())')
sub(D,'return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"media preparation requires its exact original child-content root").into())',
      'return Err(MediaError::Payload(port.to_owned(),"the document changed while this export was prepared".into()).into())')
# a configuration command is decoded from its own bytes, not from the document
C="🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs"
s=rd(C)
i=s.index("            let live=self.stores.store.content_revision();let revision"); j=s.index("\n",s.index("configuration worker completed against a stale",i))+1
s=s[:i]+s[j:]
s=s.replace("let mut worker=self.pending.pending_configuration_worker.take().unwrap();let operation=worker.semantic_operation();","let mut worker=self.pending.pending_configuration_worker.take().unwrap();")
wr(C,s)
