"""🩹️ An intent never holds the command lease while a task resume is in flight, and an explicit route release also drops a fresh grant: command-route-lease-review.py <tree>..."""
import sys
P = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/"
R = "semio_plugin_instance_dispatch::host_event_routing::CommandRoute::Intent"
EDITS = {
 P + "📨️dispatch/📥️staging/📣️host-event-routing/🦀️.rs": [("Self::key(route,cx).is_some_and(|key|self.leave_if_idle(key,false))}", "Self::key(route,cx).is_some_and(|key|self.leave(key))}")],
 P + "🔌️plugin-app-impl/🦀️.rs": [
  ("        if self.host_events.resumes.in_flight(){return Ok(None)}\n        let mut context=self.command_ctx();", "        let mut context=self.command_ctx();"),
  (f"        if !self.capture_command_host_event_route({R},", f"        if self.host_events.resumes.in_flight(){{if !self.original_typed_command.pending(){{self.original_command_scope.release_route({R},cx);}}return Ok(None)}}\n        if !self.capture_command_host_event_route({R},"),
 ],
}
for tree in sys.argv[1:]:
    done = {}
    for file, edits in EDITS.items():
        text = open(f"{tree}/{file}", encoding="utf-8").read()
        for old, new in edits:
            assert text.count(old) == 1, (tree, text.count(old), old[:90])
            text = text.replace(old, new)
        done[file] = text
    for file, text in done.items(): open(f"{tree}/{file}", "w", encoding="utf-8").write(text)
    print("done", tree)
