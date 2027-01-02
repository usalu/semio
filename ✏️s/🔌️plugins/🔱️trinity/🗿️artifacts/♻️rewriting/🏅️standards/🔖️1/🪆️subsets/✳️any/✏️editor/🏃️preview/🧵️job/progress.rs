pub(super) type Marker = (u64, bool, usize, usize, bool);

pub(super) fn marker(digest: u64, settled: bool, matches: usize, steps: usize, complete: bool) -> Marker {
    (digest, settled, matches, steps, complete)
}

pub(super) fn should_publish(current: Option<Marker>, published: Option<Marker>, turn: u32, interval: u32) -> bool {
    current != published && (published.is_none() || turn % interval == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_progress_follows_the_bounded_publication_fixture() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("progress-cases.json")).unwrap();
        for row in rows {
            let decode = |key| {
                let value = &row[key];
                if value.is_null() { None } else {
                    Some(marker(value[0].as_u64().unwrap(), value[1].as_bool().unwrap(), value[2].as_u64().unwrap() as usize, value[3].as_u64().unwrap() as usize, value[4].as_bool().unwrap()))
                }
            };
            assert_eq!(should_publish(decode("current"), decode("previous"), row["turn"].as_u64().unwrap() as u32, 8), row["publish"].as_bool().unwrap(), "{}", row["name"]);
        }
    }
}
