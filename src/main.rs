mod hello_bindings;

use std::ffi::CString;

use hello_bindings::{hello, User};
use hello_bindings::hello_c;

fn main() {
    
    let name = CString::new("Gavin").unwrap();
    let user = User {
        name: name.as_ptr(),
    };
    unsafe { hello(user); }
    unsafe { hello_c(); }
}
