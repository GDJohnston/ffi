
fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    build_c_lib();
    link_existing_c_lib();
}

fn build_c_lib() {
    println!("cargo::rerun-if-changed=src/hello/hello.c");
    cc::Build::new()
        .file("src/hello/hello.c")
        .compile("hello");
}

fn link_existing_c_lib() {
    // Run lib/hello_c/make.sh to make libhello_c.a
    println!("cargo:rustc-link-search=lib/hello_c");
    println!("cargo::rustc-link-lib=static=hello_c");
}