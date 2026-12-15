use std::path::Path;
use std::{env, fs};

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");

    // The names `csgt:adopt` records: the framework keeps the registered names to itself.
    let mut names: Vec<String> = fs::read_dir("database/migrations")
        .expect("database/migrations exists")
        .map(|entry| entry.expect("a readable entry").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .filter_map(|path| path.file_stem().map(|stem| stem.to_string_lossy().into_owned()))
        .collect();
    names.sort();

    let list: Vec<String> = names.iter().map(|name| format!("{name:?}")).collect();
    let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("migration_names.rs");
    fs::write(out, format!("&[{}]", list.join(", "))).expect("writes the list of migration names");
}
