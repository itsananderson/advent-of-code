use std::env;

pub fn artifact_path(subpath: &str) -> String {
    std::env::current_exe().unwrap()
        .parent().unwrap()
        .parent().unwrap()
        .parent().unwrap()
        .join("artifacts").join(subpath).to_str().unwrap().to_string()
}
