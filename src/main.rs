fn main() {
    let prog = std::env::args()
        .next()
        .unwrap_or_else(|| "dpkg-genbuilddeps".to_string());
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(sigmaos_dpkg_genbuilddeps::run(&args, &prog));
}
