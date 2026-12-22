use semio_framework_repo_dashboard_inventory::seed;

fn main() {
    let workspace = std::env::current_dir().unwrap();
    let registry = seed(&workspace);
    let mut ids = registry.entries().iter().filter(|entry| entry.verb == "dev")
        .filter_map(|entry| entry.id.strip_prefix("playground:")).collect::<Vec<_>>();
    ids.sort_unstable();
    println!("{}", serde_json::to_string(&ids).unwrap());
}
