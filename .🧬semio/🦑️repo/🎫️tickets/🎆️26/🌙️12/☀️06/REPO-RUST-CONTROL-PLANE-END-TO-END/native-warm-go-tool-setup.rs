//! 🧪️ Exercises the warm report against the actual installed Go receipt and tools partition.

use semio_framework_repo_tool_report::native_warm_setup;
use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [root, tools, program, pin] = args.as_slice() else { panic!("Expected root, tools, program and pin"); };
    let cancelled = || false;
    assert!(native_warm_setup::contracts_current(Path::new(root), &cancelled));
    for language in ["en", "de"] {
        let start = Instant::now();
        let now = u64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        let report = native_warm_setup::read(Path::new(tools), Path::new(program), pin, now, language, &cancelled)
            .expect("current, physically verified warm receipt");
        assert_eq!(report.exit, 0);
        assert_eq!(report.lines.len(), 2);
        println!("{language} {:.3}ms {}", start.elapsed().as_secs_f64() * 1_000.0, report.lines.join(" | "));
    }
}
