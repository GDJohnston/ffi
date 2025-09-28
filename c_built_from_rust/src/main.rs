mod hello_bindings;

use std::ffi::CString;
use hello_bindings::{hello, User};

fn main() {
    
    let name = CString::new("Gavin").unwrap();
    let user = User {
        name: name.as_ptr(),
    };
    unsafe { hello(user); }
}
