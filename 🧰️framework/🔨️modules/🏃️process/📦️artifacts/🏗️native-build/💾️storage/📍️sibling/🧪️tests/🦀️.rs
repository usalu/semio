use super::*;

const CORPUS: &str = include_str!("🔣️.json");
const ORACLE: &str = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🧪️tests/🐍️.py";

fn oracle() -> Value {
    let mut at = std::env::current_dir().unwrap();
    while !at.join(ORACLE).exists() { assert!(at.pop(), "workspace root not found"); }
    let corpus = at.join("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🧪️tests/🔣️.json");
    let output = std::process::Command::new("python3").args(["-I", &at.join(ORACLE).to_string_lossy(), "answers", &corpus.to_string_lossy()]).output().expect("python3 is required by the independent oracle");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).unwrap()
}

fn rows(corpus: &Value, key: &str) -> Vec<Value> { corpus[key].as_array().unwrap().clone() }

fn text(row: &Value, key: &str) -> String { row[key].as_str().unwrap().to_owned() }

#[test]
fn the_protocol_is_the_schema_constant() {
    assert_eq!((separator(), mount_directory()), ("-", "m"));
    assert!(valid_hash(&"a".repeat(40)) && !valid_hash(&"A".repeat(40)) && !valid_hash("abc") && valid_hash(&"a".repeat(8)) && !valid_hash(&"a".repeat(7)) && !valid_hash(&"a".repeat(41)));
}

#[cfg(unix)]
#[test]
fn placement_inverse_refusals_and_bad_hashes_equal_the_oracle_and_the_hand_checked_rows() {
    let (corpus, answers): (Value, Value) = (serde_json::from_str(CORPUS).unwrap(), oracle());
    for (index, row) in rows(&corpus, "placement").iter().enumerate() {
        let (parent, hash, wanted) = (text(row, "parent"), text(row, "hash"), text(row, "directory"));
        let ours = directory(Path::new(&parent), &hash).unwrap();
        assert_eq!(ours.to_string_lossy(), wanted, "{row}");
        assert_eq!(Some(ours.to_string_lossy().into_owned()), answers["placement"][index].as_str().map(str::to_owned), "{row}");
        assert_eq!(hash_of(Path::new(&parent), Path::new(&wanted)), Some(hash.clone()), "{row}");
        assert_eq!(answers["inverse"][index].as_str(), Some(hash.as_str()), "{row}");
        assert_eq!(require(Path::new(&parent), Path::new(&wanted)).unwrap(), hash);
    }
    for (index, row) in rows(&corpus, "refused").iter().enumerate() {
        let (parent, child) = (text(row, "parent"), text(row, "directory"));
        assert_eq!(hash_of(Path::new(&parent), Path::new(&child)), None, "{row}");
        assert!(answers["refused"][index].is_null(), "{row}");
        assert!(require(Path::new(&parent), Path::new(&child)).unwrap_err().contains("sibling"), "{row}");
    }
    for (index, row) in rows(&corpus, "badHash").iter().enumerate() {
        assert!(answers["badHash"][index].is_null(), "{row}");
        assert!(directory(Path::new(&text(row, "parent")), &text(row, "hash")).unwrap_err().contains("hash"), "{row}");
    }
}

#[cfg(unix)]
#[test]
fn only_the_mounted_root_of_a_sibling_is_a_child_mount() {
    let hash = "a".repeat(40);
    let (parent, child) = (PathBuf::from("/pool/p/m"), PathBuf::from(format!("/pool/p-{hash}/m")));
    assert!(mount_of(&parent, &child));
    assert!(!mount_of(&parent, &PathBuf::from("/pool/p/m/c/m")));
    assert!(!mount_of(&parent, &parent));
    assert!(!mount_of(&parent, &PathBuf::from(format!("/pool/q-{hash}/m"))));
    assert!(!mount_of(Path::new("/pool/p"), &child));
    assert_eq!(parent_directory(&parent).unwrap(), PathBuf::from("/pool/p"));
    assert!(parent_directory(Path::new("/pool/p")).is_err());
}
