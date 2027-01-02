use super::git_list_command;

#[test]
fn repository_discovery_passes_read_only_commands_without_fsmonitor() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let prefix = contract["prefix"].as_array().unwrap().iter().map(|value| value.as_str().unwrap());
    for row in contract["cases"].as_array().unwrap() {
        let arguments: Vec<_> = row["arguments"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
        let root = std::env::current_dir().unwrap();
        let command = git_list_command(&root, &arguments);
        let expected: Vec<_> = prefix.clone().chain(arguments.iter().copied()).map(std::ffi::OsStr::new).collect();
        assert_eq!(command.get_args().collect::<Vec<_>>(), expected, "{}", row["name"]);
        assert_eq!(command.get_current_dir(), Some(root.as_path()));
    }
}
