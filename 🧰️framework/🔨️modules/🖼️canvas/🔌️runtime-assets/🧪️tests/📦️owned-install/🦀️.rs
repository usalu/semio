//! 📦️ Owned Canvas asset installation refuses invalid input without reserving the process slot.
use semio_framework_canvas_assets::{emoji_font,icon_pack,FontRole,OwnedRuntimeAssets,RuntimeAsset,RuntimeAssetsInstallError};

#[test]
fn refused_owned_set_does_not_consume_or_replace_the_original_install() {
    let root=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../../..");
    let invalid=OwnedRuntimeAssets::try_from_loader(|asset| {
        if asset==RuntimeAsset::IconPack { Ok(b"not json".to_vec()) }
        else { std::fs::read(root.join(asset.repository_directory()).join(asset.file_name())) }
    }).unwrap();
    assert!(matches!(invalid.install(),Err(RuntimeAssetsInstallError::UnparseableIconPack{..})));
    assert!(emoji_font().is_none());
    assert!(icon_pack().is_none());
    let valid=OwnedRuntimeAssets::from_root(&root).unwrap();
    let pointer=valid.get(RuntimeAsset::CompilerFont(FontRole::Emoji)).as_ptr();
    valid.install().unwrap();
    assert_eq!(emoji_font().unwrap().as_ptr(),pointer);
    let duplicate=OwnedRuntimeAssets::from_root(&root).unwrap();
    assert_eq!(duplicate.install(),Err(RuntimeAssetsInstallError::AlreadyInstalled));
    assert_eq!(emoji_font().unwrap().as_ptr(),pointer);
}
