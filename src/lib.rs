use rust_dependency_1::print_full_name as dep_one_full_name;

pub fn get_version() -> String {
    "1.0.0".to_string()
}

pub fn get_name() -> String {
    "rust-dependency-2".to_string()
}

pub fn print_full_name() {
    println!("{}:{}", get_name(), get_version());
    dep_one_full_name();
}