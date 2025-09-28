unsafe extern "C" {
    pub fn hello_c();
}

fn main() {
    unsafe { hello_c(); }
}
