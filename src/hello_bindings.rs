use std::ffi::c_char;

#[repr(C)]
pub struct User {
    pub name:  *const c_char,
}
    
unsafe extern "C" {
    pub fn hello(user: User);
}
unsafe extern "C" {
    pub fn hello_c();
}