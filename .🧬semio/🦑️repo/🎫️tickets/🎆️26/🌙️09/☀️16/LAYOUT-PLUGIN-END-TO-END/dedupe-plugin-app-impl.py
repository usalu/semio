import sys
P="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs"
s=open(P,encoding="utf-8").read()
w=s.index("    fn acknowledge_witness_abandon(")
a=s.index("    fn take_typed_operation_effect(",w)
if s.count("    fn take_typed_operation_effect(")!=2 or s.index("    fn take_typed_operation_effect(")>=w: sys.exit("unexpected layout")
b=s.index("    async fn handle_action_invocation(",a)
keep='''    fn take_typed_operation_composed_result_for(&mut self, operation: u64) -> Option<ComposedGestureResult> {
        let index = self.tools.typed_composed_outbox.items.iter().position(|result| result.operation == operation)?;
        self.tools.typed_composed_outbox.items.remove(index)
    }

'''
s=s[:a]+keep+s[b:]
for n in ["fn take_typed_operation_effect(","fn handle_action(","fn take_typed_operation_composed_result_for(","fn enqueue_witness_ack_request(","async fn handle_action_invocation("]:
    print(n,s.count(n))
open(P,"w",encoding="utf-8").write(s)
