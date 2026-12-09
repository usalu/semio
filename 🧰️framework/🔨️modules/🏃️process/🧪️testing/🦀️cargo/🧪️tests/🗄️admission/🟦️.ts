import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";

/** 🦀️ Writes the dependency-free owner workspace before actual compiler planning. */
export function writeOwnerPackageV1(root:string,name="owner-package"):string{
 mkdirSync(root,{recursive:true});const manifest=join(root,"Cargo.toml");
 writeFileSync(manifest,`cargo-features = ["trim-paths"]\n[workspace]\n[profile.prototype]\ninherits = "dev"\n[package]\nname = "${name}"\nversion = "0.0.0"\nedition = "2021"\n[features]\nfeature-a = []\n[lib]\npath = "lib.rs"\n[[test]]\nname = "portable"\npath = "portable.rs"\n`);
 writeFileSync(join(root,"lib.rs"),"");writeFileSync(join(root,"portable.rs"),"");writeFileSync(join(root,"Cargo.lock"),`version = 4\n[[package]]\nname = "${name}"\nversion = "0.0.0"\n`);return manifest;
}
