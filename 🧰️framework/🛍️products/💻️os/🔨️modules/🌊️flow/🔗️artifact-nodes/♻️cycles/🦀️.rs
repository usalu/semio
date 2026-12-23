//! ♻️ A graph that would read what it writes itself is refused at the writing node.

use std::collections::BTreeSet;

/// 📎️ One node that reads or writes one artifact.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct Access {
    pub node: String,
    pub artifact_id: String,
}

/// 🔁️ The writing nodes that would change the flow's `own` document, or lie on a cycle of the wires plus one edge from each
/// writer to every reader of its artifact.
pub fn refused(own: &str, wires: &[(String, String)], reads: &[Access], writes: &[Access]) -> Vec<String> {
    let mut edges: Vec<(&str, &str)> = wires.iter().map(|(from, to)| (from.as_str(), to.as_str())).collect();
    for write in writes {
        edges.extend(reads.iter().filter(|read| read.artifact_id == write.artifact_id).map(|read| (write.node.as_str(), read.node.as_str())));
    }
    let mut refused: BTreeSet<&str> = writes.iter().filter(|write| write.artifact_id == own).map(|write| write.node.as_str()).collect();
    let cyclic = writes
        .iter()
        .map(|write| write.node.as_str())
        .filter(|&start| {
            let (mut seen, mut queue) = (BTreeSet::new(), vec![start]);
            while let Some(at) = queue.pop() {
                for &(_, target) in edges.iter().filter(|(source, _)| *source == at) {
                    if target == start {
                        return true;
                    }
                    if seen.insert(target) {
                        queue.push(target);
                    }
                }
            }
            false
        });
    refused.extend(cyclic);
    refused.into_iter().map(str::to_string).collect()
}
