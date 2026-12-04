//! 🧪️ Compares anchored generated artifacts with ordinary file creation.
use semio_framework_filesystem_workspace::Workspace;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::args_os().nth(1).ok_or("Owned fixture path required")?);
    std::fs::create_dir_all(root.join("reference"))?;
    std::fs::write(root.join("reference/receipt.json"), b"receipt")?;
    let workspace = Workspace::new(&root)?;
    workspace.publish_artifacts(&[("native/receipt.json", b"receipt")], &|| false)?;
    for item in ["", "/receipt.json"] {
        let mode = |group| std::fs::metadata(root.join(format!("{group}{item}")))
            .map(|file| file.permissions().mode() & 0o777);
        assert_eq!(mode("native")?, mode("reference")?);
    }
    assert_eq!(std::fs::read(root.join("native/receipt.json"))?, b"receipt");
    Ok(())
}
