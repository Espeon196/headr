use clap::Parser;


fn main() {
    let matches = headr::Args::parse();

    if let Err(err) = headr::run(matches) {
        eprintln!("{}", err);
        std::process::exit(1);
    }
}
