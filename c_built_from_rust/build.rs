
fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    build_c_lib();
}

fn build_c_lib() {
    println!("cargo::rerun-if-changed=lib/hello/hello.c");
    cc::Build::new()
        .file("lib/hello/hello.c")
        .compile("hello");
}