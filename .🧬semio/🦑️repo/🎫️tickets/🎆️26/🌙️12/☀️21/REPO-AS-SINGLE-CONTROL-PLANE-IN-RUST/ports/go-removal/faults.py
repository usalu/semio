"""🚑️ Turn 11: three faults of today's Rust coordinator, a case for each, and the differential HTTP case told which ticket members differ until the Go server goes.

Usage / Aufruf: python3 -B faults.py [--check | --apply | --overlay DIR]"""
from patch import MODULES, Patch

patch = Patch()
C = MODULES + "🖥️server/🎛️coordinator/"

encoding = C + "🔢️event-encoding/🦀️.rs"
patch.edit(encoding, "    pub max_log_bytes: u64,\n", """    pub max_log_bytes: u64,
    /// 💓️ How often the holder of the store lock renews it.
    pub lock_heartbeat: std::time::Duration,
    /// 🕸️ The age at which a lock that nobody renews is taken over.
    pub lock_stale: std::time::Duration,
""")
patch.edit(encoding, "            max_log_bytes: 1 << 30,\n", """            max_log_bytes: 1 << 30,
            lock_heartbeat: std::time::Duration::from_secs(5),
            lock_stale: std::time::Duration::from_secs(30),
""")

append = C + "🔐️store-append/🦀️.rs"
patch.edit(append, "                    return Ok(StoreGuard { holder: absolute, lock_path });\n", "                    return Ok(StoreGuard::held(absolute, lock_path, self.limits.lock_heartbeat));\n")
patch.edit(append, "is_some_and(|age| age > Duration::from_secs(30));", "is_some_and(|age| age > self.limits.lock_stale);")

recovery = C + "♻️store-recovery/🦀️.rs"
patch.edit(recovery, """    pub(super) lock_path: PathBuf,
}""", """    pub(super) lock_path: PathBuf,
    heartbeat: Option<(std::sync::mpsc::Sender<()>, std::thread::JoinHandle<()>)>,
}

impl StoreGuard {
    /// 💓️ Holds a created lock file and renews it until the guard is dropped.
    pub(super) fn held(holder: PathBuf, lock_path: PathBuf, every: Duration) -> Self {
        let (stop, stopped) = std::sync::mpsc::channel::<()>();
        let renewed = lock_path.clone();
        let beat = std::thread::spawn(move || {
            while let Err(std::sync::mpsc::RecvTimeoutError::Timeout) = stopped.recv_timeout(every) {
                if let Ok(file) = OpenOptions::new().write(true).open(&renewed) {
                    let _ = file.set_modified(SystemTime::now());
                }
            }
        });
        Self { holder, lock_path, heartbeat: Some((stop, beat)) }
    }
}""")
patch.edit(recovery, """    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.lock_path);""", """    fn drop(&mut self) {
        if let Some((stop, beat)) = self.heartbeat.take() {
            drop(stop);
            let _ = beat.join();
        }
        let _ = std::fs::remove_file(&self.lock_path);""")

patch.edit(C + "📚️repository/🦀️.rs", """                Err(StoreError::SequenceConflict(_)) => self.reload()?,
""", """                Err(StoreError::SequenceConflict(_)) => self.reload()?,
                Err(committed @ StoreError::PendingCleanup(_)) => {
                    self.reload()?;
                    drop(guard);
                    return Err(committed);
                }
""")

records = C + "🧾️projection-records/🦀️.rs"
patch.edit(records, "    pub emoji: String,\n", "")
patch.edit(records, "    pub github_issue: String,\n    pub created_at", "    pub github_issue: String,\n    pub goal: String,\n    pub parent: Option<String>,\n    pub created_at")
patch.edit(records, '        object.insert("emoji".to_string(), Value::String(self.emoji.clone()));\n', "")
patch.edit(records, '        object.insert("created_at".to_string(), Value::String(self.created_at.clone()));\n        object.insert("closed_at"', '        object.insert("goal".to_string(), Value::String(self.goal.clone()));\n        object.insert("parent".to_string(), self.parent.clone().map_or(Value::Null, Value::String));\n        object.insert("created_at".to_string(), Value::String(self.created_at.clone()));\n        object.insert("closed_at"')
patch.edit(records, '            emoji: text("emoji"),\n', "")
patch.edit(records, '            github_issue: text("github_issue"),\n', '            github_issue: text("github_issue"),\n            goal: text("goal"),\n            parent: value.get("parent").and_then(Value::as_str).map(str::to_string),\n')
patch.edit(C + "🎫️ticket-routes/🦀️.rs", '            github_issue: text("github_issue"),\n', '            github_issue: text("github_issue"),\n            goal: text("goal"),\n            parent: Some(text("parent")).filter(|parent| !parent.is_empty()),\n')

case = C + "🧪️tests/🌐️http-route-contract/"
fixture = C + "🧪️tests/🧫️fixtures/🌐️http-route-contract/🌐️requests.json"
patch.edit(fixture, '  "volatileKeys": [', '  "differingTicketKeys": ["emoji", "goal", "parent"],\n  "volatileKeys": [')
rust = case + "🦀️.rs"
patch.edit(rust, "    volatile: Vec<String>,\n}", "    volatile: Vec<String>,\n    differing: Vec<String>,\n}")
patch.edit(rust, """            .unwrap_or_default(),
    })""", """            .unwrap_or_default(),
        differing: parsed.get("differingTicketKeys").and_then(SerdeJson::as_array).map(|keys| keys.iter().filter_map(SerdeJson::as_str).map(str::to_string).collect()).unwrap_or_default(),
    })""")
patch.edit(rust, "fn normalize_body(raw: &str, volatile: &[String]) -> Json {", "fn normalize_body(raw: &str, volatile: &[String], differing: &[String]) -> Json {")
patch.edit(rust, "        Ok(value) => json_of(&scrub(&value, volatile)),", "        Ok(value) => json_of(&scrub(&value, volatile, differing)),")
patch.edit(rust, "fn scrub(value: &SerdeJson, volatile: &[String]) -> SerdeJson {", "fn scrub(value: &SerdeJson, volatile: &[String], differing: &[String]) -> SerdeJson {")
patch.edit(rust, "            for (key, item) in entries {\n", "            for (key, item) in entries {\n                if entries.contains_key(\"github_issue\") && differing.contains(key) {\n                    continue;\n                }\n")
patch.edit(rust, "                out.insert(key.clone(), scrub(item, volatile));", "                out.insert(key.clone(), scrub(item, volatile, differing));")
patch.edit(rust, "SerdeJson::Array(items.iter().map(|item| scrub(item, volatile)).collect())", "SerdeJson::Array(items.iter().map(|item| scrub(item, volatile, differing)).collect())")
patch.edit(rust, '("body".to_string(), normalize_body(&body, &fixture.volatile)),', '("body".to_string(), normalize_body(&body, &fixture.volatile, &fixture.differing)),')
go = case + "🐹️.go"
patch.edit(go, """	VolatileKeys []string       `json:"volatileKeys"`
}""", """	VolatileKeys []string       `json:"volatileKeys"`
	Differing    []string       `json:"differingTicketKeys"`
}""")
patch.edit(go, "status, body, err := issueWithVolatile(service.Address, request, fixture.VolatileKeys)", "status, body, err := issueWithVolatile(service.Address, request, fixture.VolatileKeys)\n		body = withoutTicketKeys(body, fixture.Differing)")
patch.edit(go, "func contains(values []string, expected string) bool {", """func withoutTicketKeys(value any, differing []string) any {
	switch typed := value.(type) {
	case map[string]any:
		_, ticket := typed["github_issue"]
		out := map[string]any{}
		for key, item := range typed {
			if !ticket || !contains(differing, key) {
				out[key] = withoutTicketKeys(item, differing)
			}
		}
		return out
	case []any:
		out := make([]any, len(typed))
		for index, item := range typed {
			out[index] = withoutTicketKeys(item, differing)
		}
		return out
	default:
		return value
	}
}

func contains(values []string, expected string) bool {""")

root = C + "🦀️.rs"
patch.edit(root, "mod tests;", 'mod tests;\n\n#[cfg(test)]\n#[path = "./🧪️tests/🪪️installed-faults/🦀️.rs"]\nmod installed_fault_tests;')
patch.files("faults")
patch.finish()
