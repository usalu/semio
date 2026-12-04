use semio_framework_repo_cache_store::{MountedGraphRoster,StoreIdentityError};
use std::time::{Instant,Duration};
fn main() {
    let a:Vec<_> = std::env::args().skip(1).collect();
    let deadline = Instant::now()+Duration::from_secs(8);
    assert_eq!(MountedGraphRoster::observe(&a[0],&a[1],&a[2],deadline,&|| true),Err(StoreIdentityError::Cancelled));
    let roster = MountedGraphRoster::observe(&a[0],&a[1],&a[2],deadline,&|| false).unwrap();
    println!("descendants={}",roster.descendants());
    assert!(MountedGraphRoster::observe(&a[0],&a[1],"/dev/disk999999",deadline,&|| false).is_err());
}
