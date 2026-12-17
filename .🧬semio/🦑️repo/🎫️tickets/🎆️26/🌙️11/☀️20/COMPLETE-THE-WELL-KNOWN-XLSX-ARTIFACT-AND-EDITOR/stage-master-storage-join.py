from pathlib import Path
import hashlib,json
t=Path(__file__).parent.resolve()
b=t/"🗑️generated/master-storage-cursor"
actor=(t/"master-storage-actor.rs").read_text()
a=actor.index("/// 🧾 One exact storage operation")
z=actor.index("/// 🚦 An admitted storage turn",a)
actor=actor[:a]+"use super::storage_cursor::{StorageRequest,StorageReply,StorageTicket};\n\n"+actor[z:]
needle="    /// ♻️ Returns a private tail before discarding an unfinished ticket."
retire="    /// ♻️ Settles the exact outstanding ticket, then closes the arena on later turns.\n    pub(super) fn retire_turn(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(bool,RetainedCloneProgress),StorageFailure>{\n        if let Some(ticket)=self.active{\n            if self.reply.is_some(){let turn=self.acknowledge(ticket,effect);return RetainedWorkOutcome{work:turn.work,result:turn.result.map(|(_,p)|(false,p))}}\n            let turn=self.cancel(ticket,effect);\n            return RetainedWorkOutcome{work:turn.work,result:turn.result.map(|turn|match turn{\n                StorageTurn::Pending(p)|StorageTurn::Reply(_,p)=>(false,p)\n            })}\n        }\n        let turn=self.close(effect);\n        RetainedWorkOutcome{work:turn.work,result:turn.result.map(|turn|match turn{\n            StorageCloseTurn::Pending(p)=>(false,p),StorageCloseTurn::Complete(p)=>(true,p)\n        })}\n    }\n"
assert actor.count(needle)==1
actor=actor.replace(needle,retire+needle)
out=t/"🗑️generated/master-storage-join";out.mkdir(parents=True,exist_ok=True)
(out/"actor.rs").write_text(actor)
h=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
(out/"manifest.json").write_text(json.dumps({"actor_base":h(t/"master-storage-actor.rs"),"cursor_base":h(b/"cursor.rs"),"handoff_base":h(b/"handoff.rs"),"actor_candidate":h(out/"actor.rs")},indent=2)+"\n")
print("actor",h(out/"actor.rs"))
