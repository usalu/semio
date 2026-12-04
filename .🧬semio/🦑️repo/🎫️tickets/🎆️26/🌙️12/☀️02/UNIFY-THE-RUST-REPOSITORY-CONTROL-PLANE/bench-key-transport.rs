fn main() {
    let count = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink()).unwrap();
    println!("{count}");
}
