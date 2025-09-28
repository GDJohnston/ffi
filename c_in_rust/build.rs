
fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    link_existing_c_lib();
}

fn link_existing_c_lib() {
    // Run lib/hello_c/make.sh to make libhello_c.a
    println!("cargo:rustc-link-search=lib/hello_c");
    println!("cargo::rustc-link-lib=static=hello_c");
}