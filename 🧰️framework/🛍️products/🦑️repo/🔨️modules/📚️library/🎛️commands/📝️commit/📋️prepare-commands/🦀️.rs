//! 📋️ The copy-paste blocks of a prepare run: signed tag, squash, push and the all-in-one line.

fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\"'\"'"))
}

fn block(command: &str) -> String {
    format!("```\n{command}\n```")
}

/// 🏷️ The signed annotated tag command; the object name and the message are the same.
pub fn format_git_signed_tag_command(tag_name: &str, head: &str) -> String {
    let q = quote(tag_name);
    format!("git tag -s -m {q} {q} {head}")
}

/// 📋️ The four fenced blocks.
pub fn format_commit_prepare_commands(tag_name: &str, wip_sha: &str, message_file: Option<&str>) -> String {
    let message = message_file.unwrap_or(".git/compose-commit-message");
    let tag = format_git_signed_tag_command(tag_name, "HEAD");
    let squash = format!("git reset --soft {wip_sha} && git commit -S -F {}", quote(message));
    let push = "git push --follow-tags".to_owned();
    let all = format!("{tag} && {squash} && {push}");
    format!("{}\n", [tag, squash, push, all].iter().map(|command| block(command)).collect::<Vec<_>>().join("\n\n"))
}

/// 🤖️ The prepare-only reply: four blocks, the tag name and the full message.
pub fn format_commit_prepare_agent_reply(tag_name: &str, wip_sha: &str, message_file: Option<&str>, commit_message: &str) -> String {
    format!("{}{}\n\n{}\n", format_commit_prepare_commands(tag_name, wip_sha, message_file), block(tag_name.trim()), block(commit_message.trim_end()))
}
