use std::io::{Read, Write};

fn main() {
    let mut request=String::new();
    if std::io::stdin().read_to_string(&mut request).is_err(){std::process::exit(2);}
    let witness=std::env::var_os("SEMIO_TEST_STOP_AFTER_FIRST_RETIRE").map(std::path::PathBuf::from);
    let stopped=||witness.as_ref().is_some_and(|path|!path.exists());
    let code=match semio_framework_repo_cache_store::retire_products_files(&request,75,&stopped) {
        Ok(mut bytes)=>{
            bytes.push(b'\n');
            std::io::stdout().write_all(&bytes).map(|_|0).unwrap_or(1)
        }
        Err(code)=>code,
    };
    std::process::exit(code);
}
