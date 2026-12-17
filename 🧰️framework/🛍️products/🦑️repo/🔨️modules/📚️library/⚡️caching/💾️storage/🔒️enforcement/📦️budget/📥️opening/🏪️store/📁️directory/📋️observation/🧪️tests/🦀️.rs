use super::*;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};

fn facts(path: &Path) -> Directory {
    let row = fs::symlink_metadata(path).unwrap();
    Directory { dev: row.dev(), ino: row.ino(), mode: row.mode() }
}

fn proof(directory: &Path, filesystem: u64, physical: u64) -> Result<DirectoryAttachment, DirectoryAttachmentError> {
    DirectoryAttachment::observe(directory, filesystem, physical, &|| false)
}

#[test]
fn matches_original_attachment_corpus() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let filesystem = corpus["filesystemBytes"].as_u64().unwrap();
    let physical = corpus["maximumPhysicalBytes"].as_u64().unwrap();
    let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).canonicalize().unwrap();
    let home = scratch.join(format!("graph-attachment-{}",std::process::id()));
    fs::create_dir(&home).unwrap();
    for (index,row) in corpus["rows"].as_array().unwrap().iter().enumerate() {
        let directory = home.join(format!("d{index}"));
        let root = directory.join("m");
        let placeholder = directory.join("v");
        let anchor = directory.join("fixed.dir");
        let receipt = directory.join("image.json");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir(&placeholder).unwrap();
        let original = facts(&placeholder);
        fs::write(&anchor, format!("{{\"version\":1,\"kind\":\"directory-partition\",\"filesystemBytes\":{filesystem},\"maximumPhysicalBytes\":{physical},\"underlying\":{}}}\n",original.json())).unwrap();
        let stat = fs::symlink_metadata(&anchor).unwrap();
        let receipt_data = serde_json::json!({"version":1,"platform":PLATFORM,"dev":stat.dev(),"ino":stat.ino(),
            "size":stat.size(),"filesystemBytes":filesystem,"maximumPhysicalBytes":physical,
            "mountDirectory":serde_json::from_str::<serde_json::Value>(&original.json()).unwrap()});
        fs::write(&receipt,receipt_data.to_string()).unwrap();
        let actual = proof(&directory,filesystem,physical).unwrap();
        assert_eq!(actual.root(), &root);
        assert_eq!(actual.backing(), &anchor);
        assert_eq!(actual.identity().root, (facts(&root).dev,facts(&root).ino));
        assert_eq!(actual.filesystem_bytes(), filesystem);
        assert_eq!(actual.maximum_physical_bytes(), physical);
        assert!(actual.declares_case_sensitive());

        let alias = directory.join("other");
        let changed_receipt = |key: &str, value: serde_json::Value| {
            let mut receipt_data = receipt_data.clone();
            receipt_data[key] = value;
            fs::write(&receipt,receipt_data.to_string()).unwrap();
        };
        let rebind_anchor_size = || changed_receipt("size",fs::metadata(&anchor).unwrap().size().into());
        let alter_anchor = |before: &str, after: &str| {
            fs::write(&anchor,fs::read_to_string(&anchor).unwrap().replace(before,after)).unwrap();
            rebind_anchor_size();
        };
        let mode = |path: &Path| fs::set_permissions(path, fs::Permissions::from_mode(0o500)).unwrap();
        let case = row["case"].as_str().unwrap();
        let ready = || proof(&directory,filesystem,physical).map(|_| ());
        let published = || observe(&directory, None, &|| false);
        let outcome = match case {
            "attached" => actual.recheck(&|| false),
            "published-envelope" => published().map(|published| {
                assert_eq!(published.identity(), actual.identity());
                assert_eq!(published.filesystem_bytes(), filesystem);
                assert_eq!(published.maximum_physical_bytes(), physical);
                assert!(published.declares_case_sensitive());
            }),
            "published-envelope-mismatch" => { changed_receipt("maximumPhysicalBytes", (physical + 1).into()); published().map(|_| ()) }
            "published-envelope-underfunded" => {
                let anchor_text = fs::read_to_string(&anchor).unwrap().replace(&physical.to_string(), &filesystem.to_string());
                fs::write(&anchor, anchor_text).unwrap();
                let mut receipt_data = receipt_data.clone();
                receipt_data["size"] = fs::metadata(&anchor).unwrap().size().into();
                receipt_data["maximumPhysicalBytes"] = filesystem.into();
                fs::write(&receipt, receipt_data.to_string()).unwrap();
                published().map(|_| ())
            },
            "placeholder-exchanged" => { fs::rename(&root,&alias).unwrap();fs::rename(&placeholder,&root).unwrap();fs::rename(&alias,&placeholder).unwrap();ready() }
            "placeholder-replaced" => { fs::rename(&placeholder,&alias).unwrap();fs::create_dir(&placeholder).unwrap();ready() }
            "placeholder-mode" => { mode(&placeholder);ready() }
            "volume-mode" => { mode(&root);actual.recheck(&|| false) }
            "wrong-receipt-platform" => { changed_receipt("platform","win32".into());ready() }
            "wrong-receipt-device" => { changed_receipt("dev",(stat.dev()+1).into());ready() }
            "wrong-receipt-size" => { changed_receipt("size",(stat.size()+1).into());ready() }
            "wrong-anchor-envelope" => { alter_anchor(&filesystem.to_string(),&(filesystem+1).to_string());ready() }
            "wrong-request-envelope" => proof(&directory,filesystem,physical+1).map(|_| ()),
            "noncanonical-anchor" => { alter_anchor("{\"version\"","{ \"version\"");ready() }
            "case-fold-anchor" => {
                alter_anchor("}}\n","},\"caseFold\":\"insensitive\"}\n");
                proof(&directory, filesystem, physical).map(|folded| assert!(!folded.declares_case_sensitive()))
            }
            "symlink-anchor" => { fs::rename(&anchor,&alias).unwrap();symlink(&alias,&anchor).unwrap();ready() }
            "hardlink-anchor" => { fs::hard_link(&anchor,&alias).unwrap();ready() }
            "hardlink-receipt" => { fs::hard_link(&receipt,&alias).unwrap();ready() }
            "oversize-receipt" => { fs::write(&receipt,vec![b' '; (RECEIPT_LIMIT+1) as usize]).unwrap();ready() }
            "interrupted-swap" => { fs::write(directory.join("swap.json"),[]).unwrap();ready() }
            "interrupted-publication" => { fs::create_dir(directory.join(".publication")).unwrap();ready() }
            "interrupted-retirement" => { fs::write(home.join(format!("d{index}.retire.json.pending")),[]).unwrap();ready() }
            "physical-receipt-replaced" => { fs::rename(&receipt,&alias).unwrap();fs::write(&receipt,receipt_data.to_string()).unwrap();actual.recheck(&|| false) }
            "cancelled" => {
                let checks=Cell::new(0);
                DirectoryAttachment::observe(&directory,filesystem,physical,&|| {
                    let step=checks.get();checks.set(step+1);step==24
                }).map(|_| ())
            }
            other => panic!("unknown attachment case {other}"),
        };
        let observed = match outcome {
            Ok(()) => "current", Err(Invalid) => "invalid", Err(Unavailable) => "unavailable",
            Err(Changed) => "changed", Err(Cancelled) => "cancelled", Err(DirectoryAttachmentError::Unsupported) => "unsupported",
        };
        assert_eq!(Some(observed),row[std::env::consts::OS].as_str().or(row["expected"].as_str()),"{case}");
        for path in [root,placeholder] {
            if path.is_dir() { fs::set_permissions(path,fs::Permissions::from_mode(0o700)).unwrap(); }
        }
    }
    fs::remove_dir_all(&home).unwrap();
}

#[test]
fn original_owner_probe() {
    let Some(directory) = std::env::var_os("SEMIO_REAL_DIRECTORY_ATTACHMENT") else { return; };
    let number = |name| std::env::var(name).unwrap().parse::<u64>().unwrap();
    let actual = proof(Path::new(&directory),number("SEMIO_DIRECTORY_FILESYSTEM_BYTES"),number("SEMIO_DIRECTORY_MAXIMUM_PHYSICAL_BYTES")).unwrap();
    actual.recheck(&|| false).unwrap();
    println!("original-attachment {}",serde_json::json!({"root":actual.root(),"backing":actual.backing(),"resource":actual.journal_resource(),"maximumPhysicalBytes":actual.maximum_physical_bytes()}));
}
