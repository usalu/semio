use quote::ToTokens;
use std::path::PathBuf;

fn main() {
    let root = PathBuf::from(std::env::args().nth(1).unwrap());
    let list = std::fs::read_to_string(std::env::args().nth(2).unwrap()).unwrap();
    let (mut checked, mut named, mut grouped, mut refused, mut unparsed) = (0, 0, 0, 0, 0);
    for line in list.lines().filter(|line| !line.starts_with(".🧬semio")) {
        let path = root.join(line);
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let Ok(file) = syn::parse_file(&text) else { unparsed += 1; continue };
        for item in file.items {
            let syn::Item::Enum(item) = item else { continue };
            let derives = item.attrs.iter().any(|attr| attr.path().is_ident("derive") && attr.to_token_stream().to_string().contains("Mutations"));
            if !derives { continue }
            let attrs = item.attrs.iter().filter(|attr| attr.path().is_ident("mutations")).map(|attr| attr.to_token_stream().to_string()).collect::<String>();
            if attrs.contains("retire_cold") { named += 1; continue }
            if attrs.contains("grouped") { grouped += 1; continue }
            checked += 1;
            let input: syn::DeriveInput = syn::parse2(item.to_token_stream()).unwrap();
            let authority = h217_laws::MutationAggregateSourceAuthority { mutation_root: path.parent().unwrap().to_path_buf(), source_path: path.clone() };
            if let Err(error) = h217_laws::require_retire_cold(&input, &authority) { refused += 1; println!("REFUSED {}: {}", line, error.to_string().lines().next().unwrap()); }
        }
    }
    println!("checked={checked} named={named} grouped={grouped} refused={refused} unparsed={unparsed}");
}
