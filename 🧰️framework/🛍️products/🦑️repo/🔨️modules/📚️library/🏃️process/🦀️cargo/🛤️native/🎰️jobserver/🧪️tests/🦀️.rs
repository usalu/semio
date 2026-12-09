//! 🧪 Proves the job token pool against the `jobserver` crate, the third-party implementation of the same protocol.
//! @see ../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎰️jobserver/🧬️schema/🔣️.json

use crate::Jobserver;
use std::path::PathBuf;

fn scratch(name: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis());
    let path = std::env::temp_dir().join(format!("semio-nt-{name}-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn the_pool_serves_the_jobserver_crate_and_the_other_way_around() {
    let directory = scratch("jobserver");
    let pool = Jobserver::create(4, &directory).unwrap();
    for (name, value) in pool.environment() { std::env::set_var(name, value); }
    let client = unsafe { jobserver::Client::from_env_ext(true) }.client.expect("the jobserver crate reads our environment");
    let tokens: Vec<_> = (0..3).map(|_| client.acquire().expect("token")).collect();
    let implicit = pool.try_acquire().expect("the implicit slot");
    assert!(pool.try_acquire().is_none(), "the three fifo tokens are held by the crate client");
    drop(implicit);
    drop(tokens);
    let slots: Vec<_> = (0..4).filter_map(|_| pool.try_acquire()).collect();
    assert_eq!(slots.len(), 4);
}
