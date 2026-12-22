pub fn main() {
    println!("cargo::rerun-if-changed=icons.toml");
    iced_lucide::build("icons.toml").expect("Build icon module");
}
